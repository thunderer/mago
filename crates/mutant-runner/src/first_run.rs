use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::Instant;

use rayon::iter::IndexedParallelIterator;
use rayon::iter::IntoParallelRefIterator;
use rayon::iter::ParallelIterator;
use serde::Deserialize;

use mago_allocator::LocalArena;
use mago_database::file::File;
use mago_mutator::mutant::Mutant;
use mago_syntax::settings::ParserSettings;

use crate::discovery::Discovery;
use crate::discovery::PHP;
use crate::discovery::TestSettings;
use crate::discovery::discover;
use crate::error::RunnerError;
use crate::instrumentation::MutantProbes;
use crate::instrumentation::PROBES_PER_MUTANT;
use crate::instrumentation::ProbeId;
use crate::instrumentation::ProbeSettings;
use crate::instrumentation::instrument;
use crate::memory::MemoryUse;
use crate::mutant_run::remove_directory;
use crate::observer;
use crate::observer::Observer;
use crate::process::read_last_output;
use crate::process::run_with_limit;
use crate::reach::MutantReach;
use crate::reach::Reach;
use crate::reach::Test;
use crate::reach::TestIndex;
use crate::reach::create_reaches;
use crate::reach::deserialize_nanoseconds;
use crate::run_directory::RunConfiguration;
use crate::run_directory::RunDirectory;
use crate::run_directory::canonicalize;
use crate::run_directory::write_file;
use crate::runtime::PREPEND_FILE;
use crate::runtime::RUN_VARIABLE;

const PROBES: ProbeSettings = ProbeSettings { site_reach: true };

/// A source file with the mutants to test.
#[derive(Debug, Clone)]
pub struct MutatedSource<'source> {
    pub file: &'source File,
    pub mutants: Vec<&'source Mutant>,
}

/// The result of a test run without mutants.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct FirstRun {
    pub discovery: Discovery,
    /// The time of the PHPUnit process.
    pub duration: Duration,
    /// The tests, in the order in which PHPUnit runs them.
    pub tests: Vec<Test>,
    /// The longest time between the end of a test and the start of the next one.
    pub longest_pause: Duration,
    /// The CPU time of the PHPUnit process until it runs the tests, with the data providers.
    pub loading_cpu_time: Duration,
    /// The CPU time of this process between the tests, and before the first one.
    pub pause_cpu_time: Duration,
    pub memory: MemoryUse,
    pub(crate) reaches: Vec<Reach>,
    pub(crate) probes: Vec<Vec<Option<MutantProbes>>>,
    pub(crate) missed: Vec<bool>,
    /// The test files that change the entries of a directory of the project, by the path of the directory.
    pub(crate) writers: BTreeMap<PathBuf, BTreeSet<PathBuf>>,
}

#[derive(Debug, Deserialize)]
struct Report {
    tests: Vec<Test>,
    #[serde(deserialize_with = "deserialize_nanoseconds")]
    longest_pause: Duration,
    #[serde(deserialize_with = "deserialize_nanoseconds")]
    loading_cpu_time: Duration,
    #[serde(deserialize_with = "deserialize_nanoseconds")]
    pause_cpu_time: Duration,
    memory: MemoryUse,
    reached: BTreeMap<ProbeId, Vec<TestIndex>>,
    outside: Vec<ProbeId>,
    loading: Vec<ProbeId>,
    missed: Vec<PathBuf>,
}

impl FirstRun {
    /// Returns the tests that can detect a mutant, by the position of its source and its position in the source.
    #[must_use]
    pub fn get_reach(&self, source: usize, mutant: usize) -> MutantReach<'_> {
        match self.probes[source][mutant] {
            Some(_) if self.missed[source] => MutantReach::Unknown,
            Some(MutantProbes { site, .. }) => MutantReach::Function(&self.reaches[site as usize]),
            None => MutantReach::OnLoad,
        }
    }

    /// Checks if PHP loads a source in a way that the file wrapper does not see after PHPUnit starts.
    #[must_use]
    pub fn is_missed(&self, source: usize) -> bool {
        self.missed[source]
    }

    /// Drops the mutants for which `is_kept` returns false. It gets the position of the source of a mutant, and the
    /// position of the mutant in this source. The other mutants move to the free positions.
    pub fn retain_mutants(&mut self, is_kept: impl Fn(usize, usize) -> bool) {
        for (source, probes) in self.probes.iter_mut().enumerate() {
            let mut mutants = 0..;
            probes.retain(|_| mutants.next().is_some_and(|mutant| is_kept(source, mutant)));
        }
    }

    /// Returns the tests that reach a function-like of a source that contains a mutant.
    #[must_use]
    pub fn get_tests_of_source(&self, source: usize) -> Vec<TestIndex> {
        let probes: BTreeSet<ProbeId> = self.probes[source].iter().flatten().map(|probes| probes.function).collect();
        let tests: BTreeSet<TestIndex> =
            probes.into_iter().flat_map(|probe| &self.reaches[probe as usize].tests).copied().collect();

        tests.into_iter().collect()
    }

    /// Returns the number of mutants that each test reaches.
    pub(crate) fn count_mutants_per_test(&self) -> Vec<u32> {
        let mut mutants = vec![0; self.tests.len()];
        for (source, probes) in self.probes.iter().enumerate() {
            for mutant in 0..probes.len() {
                if let MutantReach::Function(reach) = self.get_reach(source, mutant) {
                    for &test in &reach.tests {
                        mutants[test as usize] += 1;
                    }
                }
            }
        }

        mutants
    }
}

impl ProbedSources {
    /// Writes a copy of each source with the probes for its mutants.
    ///
    /// # Errors
    ///
    /// Returns an error if a copy is not valid PHP, or if it cannot be written.
    pub fn create(
        parser_settings: ParserSettings,
        sources: &[MutatedSource<'_>],
        run_directory: &RunDirectory,
    ) -> Result<Self, RunnerError> {
        write_sources(parser_settings, sources, run_directory)
    }
}

/// Runs the test suite of a project once, and finds the tests that reach each mutant.
///
/// The tests run in the default order against the original code with probes. The project does not change.
///
/// Returns `None` if `is_cancelled` becomes true before the tests end.
///
/// # Errors
///
/// Returns an error if the test suite does not pass, does not finish in `time_limit`, or cannot run.
pub fn run(
    settings: &TestSettings,
    sources: ProbedSources,
    time_limit: Duration,
    is_cancelled: &AtomicBool,
    run_directory: &RunDirectory,
) -> Result<Option<FirstRun>, RunnerError> {
    let discovery = discover(settings, run_directory)?;

    let ProbedSources { includes, probes, probe_count, paths } = sources;
    let report = run_directory.path().join("report.json");
    let children = run_directory.path().join("children.log");
    write_file(&children, "")?;

    let configuration = RunConfiguration {
        includes,
        reads: BTreeMap::from([(discovery.configuration.clone(), run_directory.configuration_file())]),
        report: report.clone(),
        progress: run_directory.path().join("progress.log"),
        children: Some(children),
        observer: Some(run_directory.path().join("observer.sock")),
        narrow: true,
        barrier: None,
        memory_limit: None,
    };
    let configuration_path = run_directory.path().join("run.json");
    configuration.write(&configuration_path)?;

    let output = run_directory.path().join("output.log");
    let temporary_directory = run_directory.path().join("temporary");
    std::fs::create_dir_all(&temporary_directory)
        .map_err(|source| RunnerError::File { path: temporary_directory.clone(), source })?;
    let mut command = create_command(settings, &discovery, run_directory, &configuration_path, None);
    command.env("TMPDIR", &temporary_directory);
    let observer = observer::start(&settings.directory, &run_directory.path().join("observer.sock"));
    let start = Instant::now();
    let status = run_with_limit(&mut command, &output, time_limit, |_| is_cancelled.load(Ordering::Relaxed))?;
    let duration = start.elapsed();
    let writers = observer.map(Observer::stop).unwrap_or_default();
    let _ = remove_directory(&temporary_directory);

    match status {
        Some(status) if status.success() => {}
        Some(status) => {
            return Err(RunnerError::NotGreen { status: status.to_string(), output: read_last_output(&output) });
        }
        None if is_cancelled.load(Ordering::Relaxed) => return Ok(None),
        None => return Err(RunnerError::TimedOut { limit: time_limit, output: read_last_output(&output) }),
    }

    let Report { tests, longest_pause, loading_cpu_time, pause_cpu_time, memory, reached, outside, loading, missed } =
        read_report(&report, &output)?;
    let missed = paths.iter().map(|path| path.as_ref().is_some_and(|path| missed.contains(path))).collect();

    let reaches = create_reaches(&tests, probe_count, reached, &outside, &loading);

    Ok(Some(FirstRun {
        discovery,
        duration,
        tests,
        longest_pause,
        loading_cpu_time,
        pause_cpu_time,
        memory,
        reaches,
        probes,
        missed,
        writers,
    }))
}

/// Returns the absolute path of a source file.
pub(crate) fn get_source_path(file: &File) -> Result<PathBuf, RunnerError> {
    match &file.path {
        Some(path) => canonicalize(path),
        None => canonicalize(Path::new(&*String::from_utf8_lossy(&file.name))),
    }
}

pub(crate) fn create_command(
    settings: &TestSettings,
    discovery: &Discovery,
    run_directory: &RunDirectory,
    configuration: &Path,
    memory_limit: Option<u64>,
) -> Command {
    let mut command = create_php_command(settings, &run_directory.runtime_file(PREPEND_FILE), memory_limit, None);
    command
        .arg(&settings.phpunit)
        .arg("--configuration")
        .arg(&discovery.configuration)
        .arg("--colors=never")
        .env(RUN_VARIABLE, configuration);

    command
}

/// The settings of the cache for compiled code in a fork server, whose child processes share it.
///
/// The cache does not change the code, keeps the comments, and compares the time of a file at each load.
const SERVER_CACHE_SETTINGS: [&str; 14] = [
    "opcache.enable=1",
    "opcache.enable_cli=1",
    "opcache.jit=disable",
    "opcache.jit_buffer_size=0",
    "opcache.optimization_level=0",
    "opcache.save_comments=1",
    "opcache.validate_timestamps=1",
    "opcache.revalidate_freq=0",
    "opcache.file_update_protection=2",
    "opcache.enable_file_override=0",
    "opcache.file_cache=",
    "opcache.preload=",
    "opcache.memory_consumption=256",
    "opcache.max_accelerated_files=32531",
];

/// Creates a PHP command without a script, which starts the runtime at first.
///
/// The settings of PHPUnit can replace the memory limit, so the runtime sets it again when they apply.
///
/// With `uncached_files`, PHP keeps compiled code in a cache, but not the code of the files that this list names.
pub(crate) fn create_php_command(
    settings: &TestSettings,
    prepend_file: &Path,
    memory_limit: Option<u64>,
    uncached_files: Option<&Path>,
) -> Command {
    let mut prepend = OsString::from("auto_prepend_file=");
    prepend.push(prepend_file);

    let mut command = Command::new(PHP);
    match uncached_files {
        Some(uncached_files) => {
            let mut list = OsString::from("opcache.blacklist_filename=");
            list.push(uncached_files);

            command.args(SERVER_CACHE_SETTINGS.iter().flat_map(|setting| ["-d", setting])).arg("-d").arg(list);
        }
        None => {
            command.args(["-d", "opcache.enable_cli=0"]);
        }
    }

    command.args(["-d", "pcov.enabled=0", "-d", "xdebug.mode=off", "-d"]).arg(prepend).current_dir(&settings.directory);
    if let Some(memory_limit) = memory_limit {
        command.arg("-d").arg(format!("memory_limit={memory_limit}"));
    }

    command
}

#[derive(Debug)]
/// The source files with probes, for the first run.
pub struct ProbedSources {
    includes: BTreeMap<PathBuf, PathBuf>,
    probes: Vec<Vec<Option<MutantProbes>>>,
    /// The number of probes, with the ones that no source uses.
    probe_count: ProbeId,
    paths: Vec<Option<PathBuf>>,
}

fn write_sources(
    parser_settings: ParserSettings,
    sources: &[MutatedSource<'_>],
    run_directory: &RunDirectory,
) -> Result<ProbedSources, RunnerError> {
    let first_probes: Vec<ProbeId> = sources
        .iter()
        .scan(0, |next, source| {
            let first = *next;
            *next += source.mutants.len() as ProbeId * PROBES_PER_MUTANT;

            Some(first)
        })
        .collect();

    let written = sources
        .par_iter()
        .zip(&first_probes)
        .enumerate()
        .map_init(LocalArena::new, |arena, (index, (source, &first_probe))| {
            arena.reset();

            let instrumented = instrument(arena, parser_settings, PROBES, source.file, &source.mutants, first_probe)?;
            let include = match (&source.file.path, &instrumented.contents) {
                (Some(path), Some(contents)) => {
                    let replacement = run_directory.source_file(index);
                    write_file(&replacement, contents)?;

                    Some((canonicalize(path)?, replacement))
                }
                (Some(path), None) if !source.mutants.is_empty() => {
                    let path = canonicalize(path)?;

                    Some((path.clone(), path))
                }
                _ => None,
            };

            Ok((include, instrumented.mutants))
        })
        .collect::<Result<Vec<_>, RunnerError>>()?;

    let mut result = ProbedSources {
        includes: BTreeMap::new(),
        probes: Vec::new(),
        probe_count: sources.iter().map(|source| source.mutants.len() as ProbeId * PROBES_PER_MUTANT).sum(),
        paths: Vec::new(),
    };
    for (include, probes) in written {
        result.probes.push(probes);
        result.paths.push(include.as_ref().map(|(path, _)| path.clone()));
        result.includes.extend(include);
    }

    Ok(result)
}

fn read_report(path: &Path, output: &Path) -> Result<Report, RunnerError> {
    let Ok(report) = std::fs::read(path) else {
        return Err(RunnerError::NoReport { output: read_last_output(output) });
    };

    serde_json::from_slice(&report).map_err(|source| RunnerError::Json { path: path.to_path_buf(), source })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::time::Duration;

    use pretty_assertions::assert_eq;

    use crate::discovery::Discovery;
    use crate::first_run::FirstRun;
    use crate::instrumentation::MutantProbes;
    use crate::memory::MemoryUse;
    use crate::reach::MutantReach;
    use crate::reach::Reach;

    fn reach(tests: &[u32]) -> Reach {
        Reach { tests: tests.to_vec(), ..Reach::default() }
    }

    fn probe(function: u32) -> Option<MutantProbes> {
        Some(MutantProbes { function, site: function })
    }

    fn create_first_run(reaches: Vec<Reach>, probes: Vec<Vec<Option<MutantProbes>>>) -> FirstRun {
        FirstRun {
            discovery: Discovery {
                phpunit_version: "13.1.14".to_string(),
                configuration: PathBuf::from("phpunit.xml"),
                bootstrap: None,
                test_paths: Vec::new(),
            },
            duration: Duration::from_secs(1),
            tests: Vec::new(),
            longest_pause: Duration::ZERO,
            loading_cpu_time: Duration::ZERO,
            pause_cpu_time: Duration::ZERO,
            memory: MemoryUse::default(),
            missed: vec![false; probes.len()],
            reaches,
            probes,
            writers: BTreeMap::new(),
        }
    }

    #[test]
    fn dropped_mutants_leave_the_first_run() {
        let mut first_run = create_first_run(
            vec![reach(&[4]), reach(&[7, 5]), Reach::default(), reach(&[6])],
            vec![vec![probe(0), probe(1), None], vec![probe(2)], vec![probe(3)]],
        );
        assert_eq!(first_run.get_tests_of_source(0), [4, 5, 7]);

        first_run.retain_mutants(|source, mutant| (source, mutant) != (0, 0) && source != 2);

        assert_eq!(first_run.get_tests_of_source(0), [5, 7]);
        assert_eq!(first_run.get_tests_of_source(2), [0; 0]);
        assert_eq!(first_run.get_reach(0, 0), MutantReach::Function(&reach(&[7, 5])));
        assert_eq!(first_run.get_reach(0, 1), MutantReach::OnLoad);
        assert_eq!(first_run.get_reach(1, 0), MutantReach::Function(&Reach::default()));
    }

    #[test]
    fn the_most_precise_probe_selects_the_tests() {
        let probes = |site| Some(MutantProbes { function: 0, site });
        let outside = Reach { outside_tests: true, ..Reach::default() };
        let first_run = create_first_run(
            vec![reach(&[1, 2, 3]), reach(&[1, 2]), Reach::default(), outside.clone()],
            vec![vec![probes(0), probes(1), probes(2), probes(3)]],
        );

        assert_eq!(first_run.get_reach(0, 0), MutantReach::Function(&reach(&[1, 2, 3])));
        assert_eq!(first_run.get_reach(0, 1), MutantReach::Function(&reach(&[1, 2])));
        assert!(!first_run.get_reach(0, 2).is_covered());
        assert_eq!(first_run.get_reach(0, 3), MutantReach::Function(&outside));
        assert_eq!(first_run.get_tests_of_source(0), [1, 2, 3]);
    }
}
