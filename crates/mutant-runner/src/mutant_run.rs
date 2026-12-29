use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::collections::VecDeque;
use std::path::Path;
use std::path::PathBuf;
use std::process::ExitStatus;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::PoisonError;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::Instant;

use serde::Deserialize;

use mago_database::file::File;
use mago_mutator::mutant::Mutant;
use mago_text_edit::TextEditor;

use crate::baseline::Baseline;
use crate::cpu_time::get_cpu_time;
use crate::discovery::TestSettings;
use crate::error::RunnerError;
use crate::first_run::FirstRun;
use crate::first_run::MutatedSource;
use crate::first_run::create_command;
use crate::first_run::create_php_command;
use crate::first_run::get_source_path;
use crate::fork_server::ForkServer;
use crate::fork_server::IS_SUPPORTED;
use crate::fork_server::LoadedCode;
use crate::fork_server::Preparation;
use crate::fork_server::Prepare;
use crate::fork_server::Request;
use crate::fork_server::Stage;
use crate::isolation::ExecutedCode;
use crate::isolation::IsolationCheck;
use crate::lane::Lane;
use crate::lane::Tasks;
use crate::leftover::Leftovers;
use crate::leftover::Listing;
use crate::load::Delay;
use crate::load::KnownDelay;
use crate::load::run_until_certain;
use crate::process::read_last_output;
use crate::process::read_output;
use crate::process::run_with_limit;
use crate::progress::EarlyEnd;
use crate::progress::OutsideTimes;
use crate::progress::Overrun;
use crate::progress::Progress;
use crate::progress::Stop;
use crate::progress::TestLimits;
use crate::run_directory::Barrier;
use crate::run_directory::RunConfiguration;
use crate::run_directory::RunDirectory;
use crate::run_directory::write_file;
use crate::runtime::PREPEND_FILE;
use crate::runtime::RUN_VARIABLE;
use crate::runtime::SERVE_FILE;
use crate::selection::Selection;
use crate::selection::Selector;
use crate::selection::get_argument_length;
use crate::serial::SerialFiles;
use crate::serial::SerialReason;
use crate::serial::add_dependents;
use crate::serial::find_serial_files;
use crate::serial::split_files;

/// The time limit of all tests of a mutant, of each single test, and of the time between two tests.
const TIME_LIMIT: TimeLimit = TimeLimit { factor: 10.0, floor: Duration::from_secs(3) };
/// The shortest limit of the CPU time of each single test. The factor is the one of `TIME_LIMIT`.
const TEST_CPU_FLOOR: Duration = Duration::from_secs(1);
const STARTUP_ATTEMPTS: usize = 5;
const SERVER_ATTEMPTS: usize = 3;
const SERVER_CHECKS: usize = 3;
const TEST_FILES_PLACEHOLDER: &str = "<!--tests-->";
/// The longest command line on Windows, in characters.
const WINDOWS_COMMAND_LINE: usize = 0x7FFF;
const CONFIRMATION_ATTEMPTS: usize = 2;
const FATAL_ERROR: &str = "Fatal error: ";
/// The text of PHPUnit 12 and later when PHP stops in a test, also if the code only exits.
const PREMATURE_END: &str = "Premature end of PHP";
/// The exit code of these versions in place of the one of the code.
const PREMATURE_EXIT_CODE: i32 = 2;
/// The number of prepared processes that a server keeps.
const PREPARED_PROCESSES: usize = 3;
/// The number of runs to check that a prepared process can run tests more than once.
const PREPARED_CHECKS: usize = 2;
const PREPARED_ATTEMPTS: usize = 3;
const STOP_ISSUES: [&str; 8] =
    ["Error", "Failure", "Deprecation", "Incomplete", "Notice", "Risky", "Skipped", "Warning"];

/// A line of the progress of a process that checks tests.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum CheckEvent {
    Test(String),
    Failed(String),
    Between,
    Finished,
}

/// The rule for a time limit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeLimit {
    /// The time limit is the expected time, multiplied by this factor.
    pub factor: f64,
    /// The shortest time limit.
    pub floor: Duration,
}

/// The reason why a mutant has its own PHP process although the other mutants have a child process.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum ProcessReason {
    /// The servers of the thread have already loaded the file of the mutant, because PHPUnit uses it.
    LoadedFile,
    /// The servers of the thread do not work.
    NoServer,
}

/// The verdict of the tests on a mutant.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum MutantStatus {
    /// PHPUnit reports a failure. `test` is the first test that fails, or the class of the tests if the code that runs
    /// before its first test fails.
    Killed { test: Option<String> },
    /// The tests pass.
    Survived,
    /// The tests do not finish in time. `test` is the test that ran at the limit, if there was one.
    TimedOut { test: Option<String> },
    /// PHP stops before PHPUnit can report a result, for example because of a fatal error.
    Error { message: String },
    /// The tests do not pass, but they also do not pass with the original code, so the mutant is not the reason. `test` is the
    /// test that fails with both, if it is known.
    Unstable { test: Option<String> },
    /// No test reaches the mutant, so no test runs.
    NotCovered,
}

/// A step of a run that [`run`] reports while it works.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum RunEvent {
    /// The search for the tests that are not safe in parallel starts.
    ParallelCheckStarted,
    /// The tests of the mutants start.
    MutantsStarted,
    /// The verdict on a mutant is known. A mutant that no test reaches has no event.
    MutantFinished,
}

/// The result of the tests against a mutant.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct MutantRun {
    pub status: MutantStatus,
    /// The number of tests that run if the mutant survives.
    pub selected_tests: usize,
    /// The reason why the mutant has its own process, or `None` if it has a child process or if no mutant has one.
    pub own_process: Option<ProcessReason>,
    /// Whether the mutant ran a test that is not safe in parallel.
    pub is_serial: bool,
    /// The first test with an issue that fails the run, such as a warning, if no test fails.
    pub issue_test: Option<String>,
}

/// The results of the tests against all mutants.
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct MutantRuns {
    /// The problems that made the runner choose another way to run tests.
    pub warnings: BTreeSet<String>,
    /// The test files that are not safe in parallel, with the reason for each of them.
    pub serial_files: SerialFiles,
    pub leftovers: Leftovers,
    /// The result of each mutant, by the position of its source and its position in the source.
    pub mutants: Vec<Vec<MutantRun>>,
}

/// The servers that a worker has started.
#[derive(Debug, Clone, Copy, Default)]
struct Servers {
    /// The number of servers that worked.
    started: usize,
    /// The longest time of a child process with one fast test.
    startup: Duration,
}

/// The end of a PHPUnit process.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum ProcessEnd {
    TimedOut,
    Exited(i32),
    /// A signal stopped the process. Its number is not known on every platform.
    Killed(Option<i32>),
}

impl ProcessEnd {
    fn from_status(status: ExitStatus) -> Self {
        status.code().map_or_else(|| Self::Killed(get_signal(status)), Self::Exited)
    }
}

#[cfg(unix)]
fn get_signal(status: ExitStatus) -> Option<i32> {
    std::os::unix::process::ExitStatusExt::signal(&status)
}

#[cfg(not(unix))]
fn get_signal(_status: ExitStatus) -> Option<i32> {
    None
}

/// The report that the runtime writes when PHPUnit finishes the tests.
#[derive(Debug, Clone, Eq, PartialEq, Deserialize)]
pub(crate) struct MutantReport {
    pub(crate) tests: usize,
    pub(crate) defect: Option<String>,
    /// The first test with an issue that fails the run, if no test fails.
    #[serde(default)]
    pub(crate) test: Option<String>,
}

#[derive(Debug)]
struct Job<'run> {
    source: usize,
    mutant: usize,
    /// The number of the mutants of a source with the same first tests.
    group: usize,
    /// The expected time of the tests.
    time: Duration,
    /// Whether another job has the same group.
    shares_tests: bool,
    /// The tests to run, in steps. A step runs if the previous one passes.
    selections: Vec<Selection<'run>>,
    /// The last steps: all tests of the test files of the other steps, without the files that one of them runs as a
    /// whole. They run if the other steps pass, because a test can depend on an earlier test of its file.
    whole_files: Vec<Selection<'run>>,
    narrow: bool,
}

/// The tests that are left for a mutant, and the result so far.
#[derive(Debug)]
struct Task<'job, 'run> {
    job: &'job Job<'run>,
    selections: VecDeque<Selection<'run>>,
    /// Whether the steps with the whole test files are in `selections`, or have run.
    runs_whole_files: bool,
    run: MutantRun,
}

/// The code that a PHPUnit process tests.
#[derive(Debug)]
struct Code {
    includes: BTreeMap<PathBuf, PathBuf>,
    narrow: bool,
    /// The connection to the process that runs the same tests at the same time, if there is one.
    barrier: Option<Barrier>,
}

/// The result of some tests.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TestResult {
    pub(crate) status: MutantStatus,
    /// The number of tests that ran, or `None` if PHPUnit does not report it.
    pub(crate) executed_tests: Option<usize>,
    pub(crate) stop: Stop,
    /// The first test with an issue that fails the run, if no test fails.
    pub(crate) issue_test: Option<String>,
    /// The kind of the time limit that the tests reached, if they did.
    pub(crate) overrun: Option<Overrun>,
    /// The shortest delay with which the tests did not reach a time limit before their end.
    pub(crate) needed_delay: Delay,
}

/// The reason why a process of the parallel check ends.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum CheckEnd {
    /// The process ends by itself.
    Exited,
    /// The process has reached a time limit.
    TimedOut,
    /// The other process of the pair has reached a time limit.
    Stopped,
}

/// The files that are not safe in parallel after a run of the parallel check.
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub(crate) struct UnsafeFiles {
    /// The files with a failure.
    pub(crate) failed: SerialFiles,
    /// The files without a result because of a time limit. Another run can have a result for them.
    pub(crate) unfinished: SerialFiles,
}

/// The next step to confirm that a mutant is the reason for a failure.
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum Confirmation {
    /// Run this test, or all the tests of the step if it is not known, with the original code.
    Original(Option<String>),
    /// Run the tests of the step with the mutant again.
    Mutant,
}

/// Some fast tests, and their result without a mutant in a separate process.
#[derive(Debug)]
struct Startup<'run> {
    selection: Selection<'run>,
    /// The next fast tests, for a check that the first ones do not allow.
    others: Vec<Selection<'run>>,
    status: MutantStatus,
    duration: Duration,
}

#[derive(Debug)]
struct Runner<'run> {
    settings: &'run TestSettings,
    first_run: &'run FirstRun,
    selector: &'run Selector<'run>,
    test_limits: TestLimits<'run>,
    sources: &'run [MutatedSource<'run>],
    paths: Vec<PathBuf>,
    configuration: String,
    run_directory: &'run RunDirectory,
    startup: Option<Startup<'run>>,
    memory_limit: Option<u64>,
    warnings: Mutex<BTreeSet<String>>,
    leftovers: Mutex<Leftovers>,
    baseline: Mutex<Baseline>,
    isolation: IsolationCheck,
    pauses: Mutex<HashMap<PreparedTests, Pause>>,
    /// Whether a prepared process can run tests more than once, or `None` if that is not checked yet.
    can_prepare: Mutex<Option<bool>>,
}

/// The files and the servers of a worker thread. Each worker runs one PHPUnit process at a time.
#[derive(Debug)]
struct Worker {
    number: usize,
    directory: PathBuf,
    temporary_directories: usize,
    slots: [ServerSlot; Stage::ALL.len()],
    delay: KnownDelay,
    servers: Servers,
}

/// The server of a worker that loads a part of the project.
#[derive(Debug, Default)]
struct ServerSlot {
    server: Option<RunningServer>,
    has_worked: bool,
    failures: usize,
}

#[derive(Debug)]
struct RunningServer {
    server: ForkServer,
    /// The code that the server has loaded. Its child processes cannot replace the files.
    loaded: LoadedCode,
    /// The prepared processes with their numbers, the oldest first.
    prepared: VecDeque<(PreparedTests, u32)>,
    /// The number of the next prepared process.
    next_prepared: u32,
    /// The directory for the temporary files of its child processes, which PHP cannot change.
    temporary_directory: PathBuf,
    /// The time of a child process with one fast test.
    startup: Duration,
}

/// The runs that can share a prepared process: they replace the same source file, and they run the same tests.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
struct PreparedTests {
    source: Option<usize>,
    files: Vec<PathBuf>,
    filter: Option<String>,
}

/// The moment at which a prepared process stops, if it does not load the file of the mutant before.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Pause {
    /// Before the first test. The data providers have run.
    BeforeTests,
    /// Before the first data provider, because its effect is not known.
    BeforeProviders,
    /// Not at all, because other code runs before the data providers.
    Never,
}

/// Runs the tests that reach each mutant against it, and stops at the first test that fails.
///
/// Each mutant has its own file, and its own process or a child process of a server. The source files of the project do not
/// change. The tests that are not safe in parallel run one after the other. A test detects a mutant only if it passes with
/// the original code after the same tests. `on_event` is called on each step.
///
/// # Errors
///
/// Returns an error if PHP does not start, or if a file of the run directory cannot be written.
pub fn run(
    settings: &TestSettings,
    threads: usize,
    first_run: &FirstRun,
    sources: &[MutatedSource<'_>],
    run_directory: &RunDirectory,
    on_event: impl Fn(RunEvent) + Sync,
) -> Result<MutantRuns, RunnerError> {
    let mut serial_files = find_serial_files(first_run);
    add_dependents(first_run, &mut serial_files);
    let known_files: Vec<PathBuf> = serial_files.keys().cloned().collect();
    let selector = Selector::new(&first_run.tests)
        .with_filter_room(get_filter_room(settings, first_run, run_directory))
        .with_serial_files(known_files.iter().map(PathBuf::as_path));
    let runner = Runner::new(settings, first_run, &selector, sources, run_directory)?;

    let mut runs: Vec<Vec<MutantRun>> =
        sources.iter().map(|mutated| vec![MutantRun::not_covered(); mutated.mutants.len()]).collect();
    let jobs = runner.create_jobs(&runs);
    if jobs.is_empty() {
        return Ok(MutantRuns { mutants: runs, ..MutantRuns::default() });
    }

    let project = Listing::create_recursive(&settings.directory);
    let threads = threads.clamp(1, jobs.len());
    let mut workers = (0..threads).map(|number| runner.create_worker(number)).collect::<Result<Vec<_>, _>>()?;

    if threads > 1 {
        on_event(RunEvent::ParallelCheckStarted);

        for (file, reason) in runner.check_parallel_safety(&mut workers, &jobs)? {
            serial_files.entry(file).or_insert(reason);
        }

        add_dependents(first_run, &mut serial_files);
    }

    on_event(RunEvent::MutantsStarted);

    let selector = Selector::new(&first_run.tests)
        .with_filter_room(get_filter_room(settings, first_run, run_directory))
        .with_serial_files(serial_files.keys().map(PathBuf::as_path))
        .with_reached_mutants(first_run.count_mutants_per_test());
    let mut runner = Runner::new(settings, first_run, &selector, sources, run_directory)?;
    let mut jobs = runner.create_jobs(&runs);
    runner.startup = runner.measure_startup(&mut workers[0], &jobs)?;

    let runner = runner;
    let startup = runner.startup.as_ref().map_or(Duration::ZERO, |startup| startup.duration);
    jobs.sort_by_cached_key(|job| {
        let times = job.selections.iter().map(|selection| runner.get_expected_time(selection, startup));

        Reverse(times.sum::<Duration>())
    });
    for job in &mut jobs {
        job.time = job.selections.iter().map(|selection| selection.time).sum();
    }

    let tasks = Tasks::new(jobs.iter().map(Task::new));
    let results = Mutex::new(Ok(Vec::with_capacity(jobs.len())));
    std::thread::scope(|scope| {
        for worker in &mut workers {
            scope.spawn(|| {
                let mut last_group = None;
                while let Some((mut task, lane)) = tasks.take(&mut last_group) {
                    let result = runner.advance(worker, &mut task);
                    let next = match result {
                        Ok(()) if task.is_finished() => {
                            on_event(RunEvent::MutantFinished);

                            if let Ok(results) = &mut *results.lock().unwrap_or_else(PoisonError::into_inner) {
                                results.push((task.job.source, task.job.mutant, task.run));
                            }

                            None
                        }
                        Ok(()) => Some(task.with_lane()),
                        Err(error) => {
                            tasks.clear();
                            *results.lock().unwrap_or_else(PoisonError::into_inner) = Err(error);

                            None
                        }
                    };

                    tasks.finish(lane.is_serial, next);
                }

                worker.stop_servers();
                let _ = remove_directory(&worker.temporary_directory());
            });
        }
    });

    for (source, mutant, run) in results.into_inner().unwrap_or_else(PoisonError::into_inner)? {
        runs[source][mutant] = run;
    }

    let mut leftovers = runner.leftovers.into_inner().unwrap_or_else(PoisonError::into_inner);
    leftovers.finish(&project);

    Ok(MutantRuns {
        warnings: runner.warnings.into_inner().unwrap_or_else(PoisonError::into_inner),
        serial_files,
        leftovers,
        mutants: runs,
    })
}

impl TimeLimit {
    /// Returns the time limit for tests that are expected to take the given time.
    #[must_use]
    #[allow(clippy::float_arithmetic)]
    pub fn get(&self, expected_time: Duration) -> Duration {
        Duration::try_from_secs_f64(expected_time.as_secs_f64() * self.factor).unwrap_or(Duration::MAX).max(self.floor)
    }
}

impl ProcessReason {
    /// Returns the name of the reason for reports.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LoadedFile => "loaded-file",
            Self::NoServer => "no-server",
        }
    }
}

impl MutantRun {
    fn not_covered() -> Self {
        Self {
            status: MutantStatus::NotCovered,
            selected_tests: 0,
            own_process: None,
            is_serial: false,
            issue_test: None,
        }
    }
}

/// Returns the longest filter that the command line of a test run has room for. Only Windows has a limit that a
/// filter can reach.
fn get_filter_room(settings: &TestSettings, first_run: &FirstRun, run_directory: &RunDirectory) -> usize {
    if !cfg!(windows) {
        return usize::MAX;
    }

    let command = create_command(settings, &first_run.discovery, run_directory, Path::new(""), Some(u64::MAX));
    let arguments = [command.get_program(), "--filter".as_ref()].into_iter().chain(command.get_args());
    let used: usize = arguments.map(|argument| get_argument_length(&argument.to_string_lossy()) + 1).sum();

    WINDOWS_COMMAND_LINE.saturating_sub(used + 1)
}

impl<'job, 'run> Task<'job, 'run> {
    /// Creates the task of a job, with the lane of its first step.
    fn new(job: &'job Job<'run>) -> (Self, Lane) {
        let selections = VecDeque::from(job.selections.clone());
        let run = MutantRun {
            status: MutantStatus::Survived,
            selected_tests: selections.iter().map(|selection| selection.tests.len()).sum(),
            own_process: None,
            is_serial: false,
            issue_test: None,
        };

        Self { job, selections, runs_whole_files: false, run }.with_lane()
    }

    fn is_finished(&self) -> bool {
        self.run.status != MutantStatus::Survived || self.selections.is_empty()
    }

    /// Adds the lane of the next step.
    fn with_lane(self) -> (Self, Lane) {
        let is_serial = self.selections.front().is_some_and(|selection| selection.is_serial);

        let lane = Lane { group: self.job.group, time: self.job.time, is_serial };
        (self, lane)
    }
}

impl<'run> Runner<'run> {
    fn new(
        settings: &'run TestSettings,
        first_run: &'run FirstRun,
        selector: &'run Selector<'run>,
        sources: &'run [MutatedSource<'run>],
        run_directory: &'run RunDirectory,
    ) -> Result<Self, RunnerError> {
        let paths = sources.iter().map(|source| get_source_path(source.file)).collect::<Result<Vec<_>, _>>()?;
        write_file(&run_directory.uncached_files_file(), list_uncached_files(&paths, run_directory.path()))?;

        let path = run_directory.mutant_configuration_file();
        let configuration =
            std::fs::read_to_string(&path).map_err(|source| RunnerError::File { path: path.clone(), source })?;

        Ok(Self {
            settings,
            first_run,
            selector,
            test_limits: TestLimits::new(
                TIME_LIMIT,
                TEST_CPU_FLOOR,
                &first_run.tests,
                OutsideTimes {
                    longest_pause: first_run.longest_pause,
                    loading_cpu_time: first_run.loading_cpu_time,
                    pause_cpu_time: first_run.pause_cpu_time,
                },
            ),
            sources,
            paths,
            configuration,
            run_directory,
            startup: None,
            memory_limit: first_run.memory.get_limit(),
            warnings: Mutex::default(),
            leftovers: Mutex::default(),
            baseline: Mutex::default(),
            isolation: IsolationCheck::default(),
            pauses: Mutex::default(),
            can_prepare: Mutex::default(),
        })
    }

    fn create_jobs(&self, runs: &[Vec<MutantRun>]) -> Vec<Job<'run>> {
        let mut jobs = Vec::new();
        for (source, runs) in runs.iter().enumerate() {
            let neighbors = self.first_run.get_tests_of_source(source);

            for mutant in 0..runs.len() {
                let reach = self.first_run.get_reach(source, mutant);
                if reach.is_covered() {
                    let mut selections = self.selector.select(reach, &neighbors);
                    let mut whole_files = self.select_whole_files(&mut selections);
                    if selections.is_empty() {
                        std::mem::swap(&mut selections, &mut whole_files);
                    }

                    jobs.push(Job {
                        source,
                        mutant,
                        group: 0,
                        time: Duration::ZERO,
                        shares_tests: false,
                        selections,
                        whole_files,
                        narrow: !self.first_run.is_missed(source),
                    });
                }
            }
        }

        let mut groups: HashMap<PreparedTests, (usize, usize)> = HashMap::new();
        for job in &mut jobs {
            let next = groups.len();
            let tests = job.selections.first().map(|selection| PreparedTests::new(Some(job.source), selection));
            if let Some(tests) = tests {
                let (group, size) = groups.entry(tests).or_insert((next, 0));
                *size += 1;
                job.group = *group;
            }
        }

        let shared: BTreeSet<usize> =
            groups.into_values().filter(|&(_, size)| size > 1).map(|(group, _)| group).collect();
        for job in &mut jobs {
            job.shares_tests = shared.contains(&job.group);
        }

        jobs
    }

    /// Selects the last steps of a mutant: all tests of the test files of its first steps, without the files that a
    /// first step runs as a whole.
    ///
    /// If all tests run anyway, the steps have all these test files, and they replace the step with the tests that the
    /// first steps leave out.
    fn select_whole_files(&self, selections: &mut Vec<Selection<'run>>) -> Vec<Selection<'run>> {
        let runs_all = selections.iter().any(|selection| selection.runs_all);
        selections.retain(|selection| !selection.runs_all);

        self.selector.select_whole_files(selections, runs_all)
    }

    fn create_worker(&self, number: usize) -> Result<Worker, RunnerError> {
        let directory = self.run_directory.path().join(number.to_string());
        create_directory(&directory)?;

        Ok(Worker {
            number,
            directory,
            temporary_directories: 0,
            slots: Default::default(),
            delay: KnownDelay::default(),
            servers: Servers::default(),
        })
    }

    /// Measures the time of a PHPUnit process with a few fast tests and without a mutant.
    ///
    /// The tests pass, if there are some near the fastest ones that pass when no other test runs before them.
    fn measure_startup(&self, worker: &mut Worker, jobs: &[Job<'run>]) -> Result<Option<Startup<'run>>, RunnerError> {
        let mut candidates: Vec<(&Job<'run>, &Selection<'run>)> =
            jobs.iter().filter_map(|job| Some((job, job.selections.first()?))).collect();
        candidates.sort_by_key(|(_, selection)| (selection.is_serial, selection.time));
        candidates.dedup_by(|(_, left), (_, right)| left.files == right.files);

        let limit = TIME_LIMIT.get(self.first_run.duration);
        let mut startup = None;
        for (position, &(job, selection)) in candidates.iter().take(STARTUP_ATTEMPTS).enumerate() {
            let file = self.prepare_source(worker, job, true)?;
            let start = Instant::now();
            let TestResult { status, .. } =
                self.run_tests(worker, self.get_code(job, &file), selection, limit, None)?;
            let duration = start.elapsed();
            let next = candidates[position + 1..].iter().map(|&(_, selection)| selection);
            let others = select_others(selection, next);
            let result = Startup { selection: selection.clone(), others, status, duration };
            if result.status == MutantStatus::Survived {
                return Ok(Some(result));
            }

            startup.get_or_insert(result);
        }

        Ok(startup)
    }

    /// Runs the next step of a task, and decides the verdict of the task so far.
    fn advance(&self, worker: &mut Worker, task: &mut Task<'_, 'run>) -> Result<(), RunnerError> {
        let Some(selection) = task.selections.pop_front() else {
            return Ok(());
        };

        self.start_server(worker, Stage::Project)?;

        let listing = selection.is_serial.then(|| Listing::create(self.first_run.writers.keys().map(PathBuf::as_path)));
        let TestResult { status, executed_tests, issue_test, .. } =
            self.judge(worker, task, &selection, listing.as_ref())?;
        let is_undecided = match &status {
            MutantStatus::Survived => executed_tests.is_some_and(|executed| executed < selection.tests.len()),
            status => matches!(status, MutantStatus::Unstable { .. }),
        };

        task.run.issue_test = issue_test.filter(|_| get_defect(&status).is_some());
        task.run.status = status;
        if is_undecided && selection.filter.is_some() {
            let selection = self.selector.without_filter(selection);

            task.run.status = MutantStatus::Survived;
            task.run.selected_tests += selection.tests.len();
            task.selections.push_front(selection);
        }

        if task.run.status == MutantStatus::Survived && task.selections.is_empty() && !task.runs_whole_files {
            task.runs_whole_files = true;
            task.run.selected_tests +=
                task.job.whole_files.iter().map(|selection| selection.tests.len()).sum::<usize>();
            task.selections.extend(task.job.whole_files.iter().cloned());
        }

        task.run.is_serial |= listing.is_some();

        Ok(())
    }

    /// Runs tests against a mutant. A few fast tests run before a long selection.
    ///
    /// The fast tests can only detect the mutant. If they do not, all tests of the selection run in their usual order, because
    /// a mutant can change a state that only a later test notices.
    fn judge(
        &self,
        worker: &mut Worker,
        task: &mut Task<'_, 'run>,
        selection: &Selection<'run>,
        listing: Option<&Listing>,
    ) -> Result<TestResult, RunnerError> {
        if let Some(fast_check) = self.selector.select_fast_check(selection, self.get_startup(worker)) {
            let result = self.judge_selection(worker, task, &fast_check, listing)?;
            if get_defect(&result.status).is_some() {
                return Ok(result);
            }
        }

        self.judge_selection(worker, task, selection, listing)
    }

    /// Runs tests against a mutant, and confirms a failure with the original code.
    ///
    /// A test that is safe in parallel needs one confirmation for all mutants, because its result depends only on the tests
    /// that run before it. It can run without them if it fails with the mutant and passes with the original code then too.
    fn judge_selection(
        &self,
        worker: &mut Worker,
        task: &mut Task<'_, 'run>,
        selection: &Selection<'run>,
        listing: Option<&Listing>,
    ) -> Result<TestResult, RunnerError> {
        let startup = self.get_startup(worker);
        let own_process = &mut task.run.own_process;
        let mut run = |selection: &Selection<'run>, is_original: bool| {
            let mut known_delay = worker.delay;
            let result = run_until_certain(
                &mut known_delay,
                |delay| {
                    let result = self.run_selection(worker, task.job, selection, is_original, delay, own_process)?;
                    if let Some(listing) = listing {
                        self.clean(listing);
                    }

                    Ok::<_, RunnerError>(result)
                },
                Delay::measure,
            );
            worker.delay = known_delay;

            result
        };
        let select = |test: Option<&String>| match test {
            Some(test) => self.selector.select_until(selection, test),
            None => selection.clone(),
        };
        let baseline = || self.baseline.lock().unwrap_or_else(PoisonError::into_inner);

        let result = run(selection, false)?;
        if let Some(test) = get_defect(&result.status)
            && listing.is_none()
            && baseline().has_failed(&select(test).tests)
        {
            return Ok(TestResult { status: MutantStatus::Unstable { test: test.cloned() }, ..result });
        }

        let proof = match listing {
            Some(_) => None,
            None => select_proof(self.selector, &baseline(), selection, &result, startup),
        };
        if let Some(alone) = proof {
            let has_passed = baseline().has_passed(&alone.tests);
            if has_passed || run(&alone, true)?.status == MutantStatus::Survived {
                baseline().add_passed(&alone.tests);

                if matches!(run(&alone, false)?.status, MutantStatus::Killed { .. } | MutantStatus::Error { .. }) {
                    return Ok(result);
                }
            }
        }

        let result = confirm(result, |step| {
            let Confirmation::Original(test) = step else {
                return run(selection, false);
            };

            let selection = select(test.as_ref());
            if listing.is_none() && baseline().has_passed(&selection.tests) {
                return Ok(TestResult {
                    status: MutantStatus::Survived,
                    executed_tests: None,
                    stop: Stop::AfterTest,
                    issue_test: None,
                    overrun: None,
                    needed_delay: Delay::NONE,
                });
            }

            let result = run(&selection, true)?;
            if listing.is_none() && result.status == MutantStatus::Survived {
                baseline().add_passed(&selection.tests);
            }

            Ok(result)
        })?;

        if let MutantStatus::Unstable { test } = &result.status
            && listing.is_none()
        {
            baseline().add_failed(&select(test.as_ref()).tests);
        }

        Ok(result)
    }

    /// Returns the time of a PHPUnit process with one fast test.
    fn get_startup(&self, worker: &Worker) -> Duration {
        if worker.servers.started > 0 {
            worker.servers.startup
        } else {
            self.startup.as_ref().map_or(Duration::ZERO, |startup| startup.duration)
        }
    }

    /// Runs tests against a mutant or the original code, in a child process of a server if that is possible.
    ///
    /// The server that has loaded the project comes first. The other one fits the mutants in the files that the project
    /// loads at its start.
    fn run_selection(
        &self,
        worker: &mut Worker,
        job: &Job<'run>,
        selection: &Selection<'run>,
        is_original: bool,
        delay: Delay,
        own_process: &mut Option<ProcessReason>,
    ) -> Result<TestResult, RunnerError> {
        let file = self.prepare_source(worker, job, is_original)?;
        if IS_SUPPORTED && own_process.is_none() {
            let mut reason = ProcessReason::NoServer;
            for stage in Stage::ALL {
                if !self.start_server(worker, stage)? {
                    continue;
                }

                if worker.has_loaded(stage, &self.paths[job.source]) {
                    reason = ProcessReason::LoadedFile;
                } else if let Some(result) =
                    self.run_forked_tests(worker, stage, job, self.get_code(job, &file), selection, is_original, delay)?
                {
                    return Ok(result);
                }
            }

            *own_process = Some(reason);
        }

        let startup = self.startup.as_ref().map_or(Duration::ZERO, |startup| startup.duration);
        let limit = TIME_LIMIT.get(self.get_expected_time(selection, startup));

        self.run_tests(worker, self.get_code(job, &file), selection, limit, Some((&self.test_limits, delay)))
    }

    fn clean(&self, listing: &Listing) {
        let mut leftovers = self.leftovers.lock().unwrap_or_else(PoisonError::into_inner);
        if let Err(error) = leftovers.clean(listing) {
            leftovers.error = Some(error.to_string());
        }
    }

    /// Runs the tests that reach a mutant without mutants, in pairs of processes that start each test at the same time.
    ///
    /// Returns the files of the tests that fail there. They pass when nothing runs beside them.
    fn check_parallel_safety(&self, workers: &mut [Worker], jobs: &[Job<'run>]) -> Result<SerialFiles, RunnerError> {
        let mut times: BTreeMap<&Path, u128> = BTreeMap::new();
        for test in &self.first_run.tests {
            *times.entry(&test.file).or_default() += test.duration.as_nanos();
        }

        let reached: BTreeSet<&Path> = jobs
            .iter()
            .flat_map(|job| job.selections.iter().chain(&job.whole_files))
            .filter(|selection| !selection.is_serial)
            .flat_map(|selection| selection.files.iter().copied())
            .collect();
        let mut files: Vec<(&Path, u128)> = Vec::with_capacity(reached.len());
        let mut seen = BTreeSet::new();
        for test in &self.first_run.tests {
            let file = test.file.as_path();
            if reached.contains(file) && seen.insert(file) {
                files.push((file, times[file]));
            }
        }

        let groups = split_files(&files, workers.len() / 2);
        let results = std::thread::scope(|scope| {
            let threads: Vec<_> = workers
                .as_chunks_mut()
                .0
                .iter_mut()
                .zip(&groups)
                .map(|(pair, group)| scope.spawn(move || self.check_files(pair, group)))
                .collect();

            threads
                .into_iter()
                .map(|thread| thread.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
                .collect::<Result<Vec<_>, RunnerError>>()
        })?;

        Ok(results.into_iter().flatten().collect())
    }

    /// Checks some files with a pair of processes. Both of them run again if one of them reaches a time limit while it waits.
    ///
    /// A failure counts in each run.
    fn check_files(&self, pair: &mut [Worker; 2], files: &[&'run Path]) -> Result<SerialFiles, RunnerError> {
        let mut unsafe_files = UnsafeFiles::default();
        let mut known_delay = KnownDelay::default();
        run_until_certain(
            &mut known_delay,
            |delay| {
                let [(first, first_files), (second, second_files)] = self.run_pair(pair, files, delay)?;
                unsafe_files.unfinished.clear();
                unsafe_files.add(first_files);
                unsafe_files.add(second_files);

                Ok::<_, RunnerError>(join_results(first, second))
            },
            Delay::measure_pair,
        )?;

        for worker in pair {
            worker.delay = known_delay;
        }

        Ok(unsafe_files.into_files())
    }

    /// Runs the tests of some files in two processes that start each test at the same time.
    fn run_pair(
        &self,
        [first, second]: &mut [Worker; 2],
        files: &[&'run Path],
        delay: Delay,
    ) -> Result<[(TestResult, UnsafeFiles); 2], RunnerError> {
        let socket = first.directory.join("barrier.sock");
        let _ = std::fs::remove_file(&socket);
        let is_stopped = Arc::new(AtomicBool::new(false));
        let leader = Barrier { socket: socket.clone(), leads: true, is_stopped: Arc::clone(&is_stopped) };
        let other = Barrier { socket, leads: false, is_stopped };

        std::thread::scope(|scope| {
            let thread = scope.spawn(move || self.run_check(second, files, other, delay));
            let result = self.run_check(first, files, leader, delay);
            let other_result = thread.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic));

            Ok([result?, other_result?])
        })
    }

    /// Runs the tests of some files in one process of a pair. If it reaches a time limit while it waits, the other process
    /// stops too.
    fn run_check(
        &self,
        worker: &mut Worker,
        files: &[&'run Path],
        barrier: Barrier,
        delay: Delay,
    ) -> Result<(TestResult, UnsafeFiles), RunnerError> {
        let selection = self.selector.create_unfiltered(files.to_vec(), false);
        let limit = TIME_LIMIT.get(self.first_run.duration);
        let is_stopped = Arc::clone(&barrier.is_stopped);
        let code = Code { includes: BTreeMap::new(), narrow: true, barrier: Some(barrier) };
        let result = self.run_tests(worker, code, &selection, limit, Some((&self.test_limits, delay)))?;
        let end = match result.overrun {
            None => CheckEnd::Exited,
            Some(Overrun::Certain) => CheckEnd::TimedOut,
            Some(overrun) => {
                if is_stopped.swap(true, Ordering::Relaxed) && overrun == Overrun::Unknown {
                    CheckEnd::Stopped
                } else {
                    CheckEnd::TimedOut
                }
            }
        };

        let events = std::fs::read_to_string(worker.progress_file()).unwrap_or_default();

        Ok((result, find_unsafe_files(&events, files, end, |test| self.selector.get_file(test))))
    }

    /// Runs tests in a child process of a server of a worker.
    ///
    /// Returns `None` if the server fails. The verdict then needs another process.
    #[allow(clippy::type_complexity)]
    fn run_forked_tests(
        &self,
        worker: &mut Worker,
        stage: Stage,
        job: &Job<'run>,
        code: Code,
        selection: &Selection<'run>,
        is_original: bool,
        delay: Delay,
    ) -> Result<Option<TestResult>, RunnerError> {
        let tests = self.get_prepared_tests(worker, stage, job, selection, is_original)?;
        let temporary_directory = worker.create_temporary_directory()?;
        if worker.get_server(stage).is_some_and(|server| server.temporary_directory != temporary_directory) {
            worker.stop_servers();
        }

        if !self.start_server(worker, stage)? {
            return Ok(None);
        }

        self.prepare_tests(worker, selection, true)?;
        let configuration = self.write_configuration(worker, code)?;
        let output = worker.output_file();
        let progress_file = worker.progress_file();
        let Some(running) = &mut worker.slots[stage as usize].server else {
            return Ok(None);
        };

        let expected_time = self.get_expected_time(selection, running.startup);
        let limit = TIME_LIMIT.get(expected_time);
        let mut progress = Progress::create(&progress_file, Some(&self.test_limits))?.with_run_limit(limit, delay);
        let request = Request::new(&configuration, selection.filter.as_deref(), delay.get_longest_time(limit));
        let end = match tests {
            Some(tests) => self.run_prepared_tests(running, tests, request, &output, &mut progress),
            None => running.server.run(request, &output, &mut progress),
        };

        match end {
            Ok(end) => Ok(Some(worker.read_result(end, progress))),
            Err(message) => {
                self.report_server_failure(worker, stage, &message);

                Ok(None)
            }
        }
    }

    /// Returns the tests to run in a prepared process, or `None` if the run does not share its first part with others.
    ///
    /// The runs with the original code confirm the results of the other ones, so they have nothing in common with them.
    fn get_prepared_tests(
        &self,
        worker: &mut Worker,
        stage: Stage,
        job: &Job<'run>,
        selection: &Selection<'run>,
        is_original: bool,
    ) -> Result<Option<PreparedTests>, RunnerError> {
        if !job.shares_tests || stage != Stage::Project || is_original || selection.is_serial {
            return Ok(None);
        }

        let tests = PreparedTests::new(Some(job.source), selection);
        if self.get_pause(&tests) == Pause::Never {
            return Ok(None);
        }

        let Ok(mut can_prepare) = self.can_prepare.try_lock() else {
            return Ok(None);
        };
        let is_possible = match *can_prepare {
            Some(is_possible) => is_possible,
            None => {
                let is_possible = self.check_prepared_process(worker)?;
                tracing::debug!("Runs can share a process: {is_possible}.");

                *can_prepare.insert(is_possible)
            }
        };

        Ok(is_possible.then_some(tests))
    }

    /// Checks a prepared process with some fast tests. The next fast tests take their place if their code does not allow a
    /// prepared process, because this says nothing about the other tests.
    fn check_prepared_process(&self, worker: &mut Worker) -> Result<bool, RunnerError> {
        let Some(startup) = &self.startup else {
            return Ok(false);
        };

        if let Some(is_possible) = self.check_prepared_tests(worker, &startup.selection, &startup.status)? {
            return Ok(is_possible);
        }

        let limit = TIME_LIMIT.get(self.first_run.duration);
        for selection in &startup.others {
            let code = Code { includes: BTreeMap::new(), narrow: true, barrier: None };
            let TestResult { status, .. } = self.run_tests(worker, code, selection, limit, None)?;
            if status == MutantStatus::Survived
                && let Some(is_possible) = self.check_prepared_tests(worker, selection, &status)?
            {
                return Ok(is_possible);
            }
        }

        Ok(false)
    }

    /// Runs some fast tests several times with a prepared process, as [`Self::create_server`] does with a server. This
    /// finds an extension of PHPUnit that does not work if it starts once for several runs.
    ///
    /// Returns `None` if the code of the tests does not allow a prepared process.
    fn check_prepared_tests(
        &self,
        worker: &mut Worker,
        selection: &Selection<'run>,
        expected: &MutantStatus,
    ) -> Result<Option<bool>, RunnerError> {
        let tests = PreparedTests::new(None, selection);
        let limit = TIME_LIMIT.get(self.first_run.duration);
        let mut checks = 0;
        while checks < PREPARED_CHECKS && self.get_pause(&tests) != Pause::Never {
            let temporary_directory = worker.create_temporary_directory()?;
            if worker.get_server(Stage::Project).is_some_and(|server| server.temporary_directory != temporary_directory)
            {
                worker.stop_servers();
            }

            if !self.start_server(worker, Stage::Project)? {
                return Ok(Some(false));
            }

            self.prepare_tests(worker, selection, true)?;
            let code = Code { includes: BTreeMap::new(), narrow: true, barrier: None };
            let configuration = self.write_configuration(worker, code)?;
            let output = worker.output_file();
            let mut progress = Progress::create(&worker.progress_file(), None)?;
            let Some(running) = &mut worker.slots[Stage::Project as usize].server else {
                return Ok(Some(false));
            };

            let request = Request::new(&configuration, selection.filter.as_deref(), limit);
            match self.run_prepared_tests(running, tests.clone(), request, &output, &mut progress) {
                Ok(end) => {
                    let TestResult { status, .. } = worker.read_result(end, progress);
                    if std::mem::discriminant(&status) != std::mem::discriminant(expected) {
                        return Ok(Some(false));
                    }

                    let is_prepared = |server: &RunningServer| server.get_prepared(&tests).is_some();
                    checks += usize::from(worker.get_server(Stage::Project).is_some_and(is_prepared));
                }
                Err(message) => {
                    self.report_server_failure(worker, Stage::Project, &message);

                    return Ok(Some(false));
                }
            }
        }

        Ok((checks == PREPARED_CHECKS).then_some(true))
    }

    /// Runs tests in a child process of a prepared process, and prepares this process first if it does not exist.
    fn run_prepared_tests(
        &self,
        running: &mut RunningServer,
        tests: PreparedTests,
        request: Request<'_>,
        output: &Path,
        progress: &mut Progress<'_>,
    ) -> Result<ProcessEnd, String> {
        if let Some(id) = running.get_prepared(&tests) {
            return running.server.run(request.with_prepared(id), output, progress);
        }

        let pause = self.get_pause(&tests);
        if pause == Pause::Never {
            return running.server.run(request, output, progress);
        }

        let is_early = pause == Pause::BeforeProviders;
        let discard = if running.prepared.len() < PREPARED_PROCESSES { None } else { running.prepared.pop_front() };
        let id = running.next_prepared;
        running.next_prepared += 1;

        let first_request = request.with_prepare(Prepare { id, is_early }, discard.map(|(_, id)| id));
        let accept = |code: &ExecutedCode| {
            let result = if is_empty(&running.temporary_directory) {
                self.isolation.check(code, &running.loaded.functions)
            } else {
                Err("temporary files exist".to_string())
            };
            if let Err(reason) = &result {
                tracing::debug!("Tests cannot share a process ({}): {reason}", if is_early { "early" } else { "late" });
            }

            result.is_ok()
        };

        match running.server.prepare(first_request, output, progress, accept)? {
            Preparation::Prepared => {
                running.prepared.push_back((tests, id));

                running.server.run(request.with_prepared(id), output, progress)
            }
            Preparation::Ended(end) => {
                let pause = if is_early { Pause::Never } else { Pause::BeforeProviders };
                self.pauses.lock().unwrap_or_else(PoisonError::into_inner).insert(tests, pause);

                Ok(end)
            }
        }
    }

    fn get_pause(&self, tests: &PreparedTests) -> Pause {
        let pauses = self.pauses.lock().unwrap_or_else(PoisonError::into_inner);

        pauses.get(tests).copied().unwrap_or(Pause::BeforeTests)
    }

    /// Starts a server of a worker if it does not run. Returns `false` if there is no server that works.
    fn start_server(&self, worker: &mut Worker, stage: Stage) -> Result<bool, RunnerError> {
        let Some(startup) = self.startup.as_ref().filter(|_| IS_SUPPORTED) else {
            return Ok(false);
        };

        while worker.get_server(stage).is_none() && worker.slots[stage as usize].failures < SERVER_ATTEMPTS {
            match self.create_server(worker, stage, startup)? {
                Ok(server) => {
                    worker.servers.started += 1;
                    worker.servers.startup = worker.servers.startup.max(server.startup);
                    worker.slots[stage as usize].has_worked = true;
                    worker.slots[stage as usize].server = Some(server);
                }
                Err(message) => self.report_server_failure(worker, stage, &message),
            }
        }

        Ok(worker.get_server(stage).is_some())
    }

    /// Starts a server, and runs some fast tests with it: the first server of a worker at first finds what a server must
    /// load. Then they run twice to check and to measure the server that has loaded it. The last run finds a child process
    /// that changes the state of the next ones when it exits.
    fn create_server(
        &self,
        worker: &mut Worker,
        stage: Stage,
        expected: &Startup<'run>,
    ) -> Result<Result<RunningServer, String>, RunnerError> {
        self.prepare_tests(worker, &expected.selection, true)?;
        let code = Code { includes: BTreeMap::new(), narrow: true, barrier: None };
        let configuration = self.write_configuration(worker, code)?;
        let temporary_directory = worker.create_temporary_directory()?;
        let socket = worker.directory.join("server.sock");
        let mut command = create_php_command(
            self.settings,
            &self.run_directory.runtime_file(PREPEND_FILE),
            self.memory_limit,
            Some(&self.run_directory.uncached_files_file()),
        );
        command
            .arg(self.run_directory.runtime_file(SERVE_FILE))
            .arg(&socket)
            .arg(&self.settings.phpunit)
            .arg(&self.first_run.discovery.configuration)
            .arg(worker.classes_file())
            .arg(stage.as_str())
            .env_remove(RUN_VARIABLE)
            .env("TMPDIR", &temporary_directory)
            .env("TEST_TOKEN", (worker.number + 1).to_string());

        let output = worker.output_file();
        let limit = TIME_LIMIT.get(self.first_run.duration);
        let request = Request::new(&configuration, expected.selection.filter.as_deref(), limit);
        let mut startup = Duration::ZERO;
        let mut loaded = None;
        let mut checks = 0;
        let result = ForkServer::start(&mut command, &socket, &output).and_then(|mut server| {
            while checks < SERVER_CHECKS {
                if loaded.is_none() && worker.classes_file().exists() {
                    loaded = Some(server.load(limit)?);
                    if !is_empty(&temporary_directory) {
                        return Err("The bootstrap file creates temporary files.".to_string());
                    }
                }

                let _ = std::fs::remove_file(worker.report_file());
                let start = Instant::now();
                let mut progress =
                    Progress::create(&worker.progress_file(), None).map_err(|error| error.to_string())?;
                let end = server.run(request, &output, &mut progress)?;
                startup = start.elapsed();

                let TestResult { status, .. } = worker.read_result(end, progress);
                if std::mem::discriminant(&status) != std::mem::discriminant(&expected.status) {
                    return Err("The tests have another result than in their own process.".to_string());
                }

                if worker.create_temporary_directory().ok().as_ref() != Some(&temporary_directory) {
                    return Err("A test leaves temporary files that cannot be deleted.".to_string());
                }

                if loaded.is_some() {
                    checks += 1;
                } else if !worker.classes_file().exists() {
                    return Err("PHP stops before it reports the classes of PHPUnit.".to_string());
                }
            }

            Ok(server)
        });

        Ok(result.map(|server| RunningServer {
            server,
            loaded: loaded.unwrap_or_default(),
            prepared: VecDeque::new(),
            next_prepared: 0,
            temporary_directory,
            startup,
        }))
    }

    /// Stops a server that does not work. The worker does not start it again if it has never worked.
    fn report_server_failure(&self, worker: &mut Worker, stage: Stage, message: &str) {
        let slot = &mut worker.slots[stage as usize];
        slot.server = None;
        slot.failures = if slot.has_worked { slot.failures + 1 } else { SERVER_ATTEMPTS };

        let output = read_last_output(&worker.output_file());
        let detail = output.lines().map(str::trim).rfind(|line| !line.is_empty() && !line.starts_with("PHPUnit "));
        let message = match detail {
            Some(line) => format!("{message} Its last output is: {line}"),
            None => message.to_string(),
        };

        self.warnings.lock().unwrap_or_else(PoisonError::into_inner).insert(message);
    }

    /// Writes the file to load in place of the source of a mutant, and returns its path.
    fn prepare_source(
        &self,
        worker: &Worker,
        job: &Job<'run>,
        use_original_code: bool,
    ) -> Result<PathBuf, RunnerError> {
        let source = &self.sources[job.source];
        let path = worker.directory.join("mutant.php");
        if use_original_code {
            write_file(&path, &source.file.contents)?;
        } else {
            write_file(&path, apply_mutant(source.file, source.mutants[job.mutant]))?;
        }

        Ok(path)
    }

    fn get_expected_time(&self, selection: &Selection<'_>, startup: Duration) -> Duration {
        if selection.runs_all { self.first_run.duration } else { startup + selection.time }
    }

    fn run_tests(
        &self,
        worker: &mut Worker,
        code: Code,
        selection: &Selection<'run>,
        limit: Duration,
        limits: Option<(&TestLimits<'_>, Delay)>,
    ) -> Result<TestResult, RunnerError> {
        self.prepare_tests(worker, selection, code.barrier.is_none())?;

        let is_stopped = code.barrier.as_ref().map(|barrier| Arc::clone(&barrier.is_stopped));
        let configuration_path = self.write_configuration(worker, code)?;
        let temporary_directory = worker.create_temporary_directory()?;
        let mut command = create_command(
            self.settings,
            &self.first_run.discovery,
            self.run_directory,
            &configuration_path,
            self.memory_limit,
        );
        command.env("TMPDIR", &temporary_directory).env("TEST_TOKEN", (worker.number + 1).to_string());
        if let Some(filter) = &selection.filter {
            command.arg("--filter").arg(filter);
        }

        let output = worker.output_file();
        let mut progress = Progress::create(&worker.progress_file(), limits.map(|(limits, _)| limits))?;
        let mut longest_time = limit;
        if let Some((_, delay)) = limits {
            progress = progress.with_run_limit(limit, delay);
            longest_time = delay.get_longest_time(limit);
        }

        let is_overdue = |process| {
            is_stopped.as_ref().is_some_and(|is_stopped| is_stopped.load(Ordering::Relaxed))
                || progress.is_overdue(Instant::now(), || get_cpu_time(process))
        };
        let end = match run_with_limit(&mut command, &output, longest_time, is_overdue)? {
            Some(status) => ProcessEnd::from_status(status),
            None => ProcessEnd::TimedOut,
        };

        Ok(worker.read_result(end, progress))
    }

    /// Writes the PHPUnit configuration of a selection, and deletes the report of the previous run.
    fn prepare_tests(
        &self,
        worker: &Worker,
        selection: &Selection<'run>,
        stops_early: bool,
    ) -> Result<(), RunnerError> {
        let mut configuration = create_phpunit_configuration(&self.configuration, &selection.files);
        if !stops_early {
            configuration = remove_stops(&configuration);
        }

        write_file(&worker.phpunit_configuration_file(), configuration)?;

        let _ = std::fs::remove_file(worker.report_file());

        Ok(())
    }

    /// Writes the configuration of the runtime for the next PHPUnit process of a worker, and returns its path.
    fn write_configuration(&self, worker: &Worker, code: Code) -> Result<PathBuf, RunnerError> {
        let configuration = RunConfiguration {
            includes: code.includes,
            reads: BTreeMap::from([(
                self.first_run.discovery.configuration.clone(),
                worker.phpunit_configuration_file(),
            )]),
            report: worker.report_file(),
            progress: worker.progress_file(),
            children: None,
            observer: None,
            narrow: code.narrow,
            barrier: code.barrier,
            memory_limit: self.memory_limit,
        };
        let path = worker.directory.join("run.json");
        configuration.write(&path)?;

        Ok(path)
    }

    fn get_code(&self, job: &Job<'run>, file: &Path) -> Code {
        Code {
            includes: BTreeMap::from([(self.paths[job.source].clone(), file.to_path_buf())]),
            narrow: job.narrow,
            barrier: None,
        }
    }
}

impl PreparedTests {
    fn new(source: Option<usize>, selection: &Selection<'_>) -> Self {
        Self {
            source,
            files: selection.files.iter().map(|file| file.to_path_buf()).collect(),
            filter: selection.filter.clone(),
        }
    }
}

impl RunningServer {
    /// Returns the number of the prepared process for some tests.
    fn get_prepared(&self, tests: &PreparedTests) -> Option<u32> {
        self.prepared.iter().find(|(prepared, _)| prepared == tests).map(|&(_, id)| id)
    }
}

impl Worker {
    fn get_server(&self, stage: Stage) -> Option<&RunningServer> {
        self.slots[stage as usize].server.as_ref()
    }

    fn has_loaded(&self, stage: Stage, file: &Path) -> bool {
        self.get_server(stage).is_some_and(|server| server.loaded.files.contains(file))
    }

    fn stop_servers(&mut self) {
        for slot in &mut self.slots {
            slot.server = None;
        }
    }

    /// Returns the path of the file with the classes that a server loads before the project.
    fn classes_file(&self) -> PathBuf {
        self.directory.join("classes.json")
    }

    fn output_file(&self) -> PathBuf {
        self.directory.join("output.log")
    }

    fn report_file(&self) -> PathBuf {
        self.directory.join("report.json")
    }

    fn progress_file(&self) -> PathBuf {
        self.directory.join("progress.log")
    }

    fn phpunit_configuration_file(&self) -> PathBuf {
        self.directory.join("phpunit.xml")
    }

    /// Reads the verdict and the number of executed tests after the end of a PHPUnit process.
    fn read_result(&self, end: ProcessEnd, mut progress: Progress<'_>) -> TestResult {
        let report: Option<MutantReport> =
            std::fs::read(self.report_file()).ok().and_then(|report| serde_json::from_slice(&report).ok());
        let executed_tests = report.as_ref().map(|report| report.tests);
        let early_end = progress.get_early_end();
        let overrun = (end == ProcessEnd::TimedOut).then(|| progress.get_overrun());
        let needed_delay = progress.get_needed_delay();
        let stop = progress.into_stop();
        let issue_test = report.as_ref().and_then(|report| get_issue_test(end, report));
        let status = classify(end, report, &stop, early_end.as_ref(), || read_output(&self.output_file()));

        TestResult { status, executed_tests, stop, issue_test, overrun, needed_delay }
    }

    fn temporary_directory(&self) -> PathBuf {
        self.directory.join(self.temporary_directories.to_string())
    }

    /// Creates an empty directory for the temporary files of a process, and deletes the previous one.
    ///
    /// A test can leave files that cannot be deleted. The next process then gets a directory with another name.
    fn create_temporary_directory(&mut self) -> Result<PathBuf, RunnerError> {
        let mut path = self.temporary_directory();
        if path.exists() && remove_directory(&path).is_err() {
            self.temporary_directories += 1;
            path = self.temporary_directory();
        }

        create_directory(&path)?;

        Ok(path)
    }
}

impl UnsafeFiles {
    /// Adds the files of another process. A file with a failure keeps it if the other process has no result for it.
    pub(crate) fn add(&mut self, files: Self) {
        self.failed.extend(files.failed);
        for (file, reason) in files.unfinished {
            if reason == SerialReason::NotChecked {
                self.unfinished.entry(file).or_insert(reason);
            } else {
                self.unfinished.insert(file, reason);
            }
        }
    }

    pub(crate) fn into_files(self) -> SerialFiles {
        let mut files = self.unfinished;
        files.extend(self.failed);

        files
    }
}

/// Returns the result of a pair of processes. Another run cannot help if one of them needs too much CPU time.
pub(crate) fn join_results(first: TestResult, second: TestResult) -> TestResult {
    let get_rank = |result: &TestResult| match result.overrun {
        Some(Overrun::Certain) => 0,
        Some(Overrun::Waiting) => 1,
        Some(Overrun::Unknown) => 2,
        None => 3,
    };

    if get_rank(&second) < get_rank(&first) { second } else { first }
}

/// Returns the test that shows a failure, if the status is one. The test is `None` if it is not known.
fn get_defect(status: &MutantStatus) -> Option<Option<&String>> {
    match status {
        MutantStatus::Killed { test } | MutantStatus::TimedOut { test } => Some(test.as_ref()),
        MutantStatus::Error { .. } => Some(None),
        _ => None,
    }
}

/// Lists the files whose code a fork server must compile in each child process: the files with mutants, because a child
/// process gets other code for one of them, and all files in the run directory, because their contents change.
///
/// Each line is the start of a path.
pub(crate) fn list_uncached_files(sources: &[PathBuf], run_directory: &Path) -> Vec<u8> {
    let run_directory = run_directory.join("");
    let mut list = Vec::new();
    for path in sources.iter().chain([&run_directory]) {
        list.extend_from_slice(path.as_os_str().as_encoded_bytes());
        list.push(b'\n');
    }

    list
}

/// Selects the test that shows a failure without the tests before it, if this can confirm the failure faster.
///
/// The mutant is the reason for the failure if this test fails with the mutant and passes with the original code. A test
/// that did not finish in time would need the whole time again, so there is no selection for it.
pub(crate) fn select_proof<'run>(
    selector: &Selector<'run>,
    baseline: &Baseline,
    selection: &Selection<'run>,
    result: &TestResult,
    startup: Duration,
) -> Option<Selection<'run>> {
    let test = match (&result.status, &result.stop) {
        (MutantStatus::Killed { test: Some(test) }, _) | (MutantStatus::Error { .. }, Stop::InTest(test)) => test,
        (MutantStatus::Error { .. }, Stop::BeforeTests) => selector.get_id(*selection.tests.first()?),
        _ => return None,
    };
    let confirmed = match &result.status {
        MutantStatus::Killed { .. } => selector.select_until(selection, test),
        _ => selection.clone(),
    };
    let alone = selector.select_alone(selection, test)?;
    if baseline.has_passed(&confirmed.tests) || baseline.has_failed(&alone.tests) {
        return None;
    }

    let runs = if baseline.has_passed(&alone.tests) { 1 } else { 2 };

    ((startup + alone.time) * runs < startup + confirmed.time).then_some(alone)
}

/// Checks a failure of the tests with a mutant.
///
/// The verdict stays if the test that failed passes with the original code. If it does not, everything runs again, because
/// the reason can be a file of a previous test. The mutant is unstable if the test never passes with the original code.
pub(crate) fn confirm<E>(
    mut result: TestResult,
    mut run: impl FnMut(&Confirmation) -> Result<TestResult, E>,
) -> Result<TestResult, E> {
    for _ in 0..CONFIRMATION_ATTEMPTS {
        let Some(test) = get_defect(&result.status) else {
            return Ok(result);
        };

        if run(&Confirmation::Original(test.cloned()))?.status == MutantStatus::Survived {
            return Ok(result);
        }

        result = run(&Confirmation::Mutant)?;
    }

    let status = match result.status {
        MutantStatus::Killed { test } | MutantStatus::TimedOut { test } => MutantStatus::Unstable { test },
        MutantStatus::Error { .. } => MutantStatus::Unstable { test: None },
        status => status,
    };

    Ok(TestResult { status, ..result })
}

/// Finds the files that are not safe in parallel in the progress of a process that ran their tests beside another one.
///
/// If the process did not reach its end, the file of its last test is not safe, and the files after it are not checked. If
/// the other process is the reason, the file of the last test is not checked either.
pub(crate) fn find_unsafe_files<'run>(
    events: &str,
    files: &[&Path],
    end: CheckEnd,
    get_file: impl Fn(&str) -> Option<&'run Path>,
) -> UnsafeFiles {
    let mut unsafe_files = UnsafeFiles::default();
    let mut last_test = None;
    let mut has_finished = false;
    let add = |files: &mut SerialFiles, test: String| {
        if let Some(file) = get_file(&test) {
            files.insert(file.to_path_buf(), SerialReason::FailsInParallel { test });
        }
    };
    for event in events.lines().filter_map(|line| serde_json::from_str(line).ok()) {
        match event {
            CheckEvent::Test(test) => last_test = Some(test),
            CheckEvent::Failed(test) => add(&mut unsafe_files.failed, test),
            CheckEvent::Between => {}
            CheckEvent::Finished => has_finished = true,
        }
    }

    if has_finished {
        return unsafe_files;
    }

    let position = last_test
        .as_deref()
        .and_then(&get_file)
        .and_then(|last| files.iter().position(|&file| file == last))
        .map_or(0, |position| position + usize::from(end != CheckEnd::Stopped));
    unsafe_files.unfinished.extend(files[position..].iter().map(|file| (file.to_path_buf(), SerialReason::NotChecked)));
    match (end, last_test) {
        (CheckEnd::Exited, Some(test)) => add(&mut unsafe_files.failed, test),
        (CheckEnd::TimedOut, Some(test)) => add(&mut unsafe_files.unfinished, test),
        (CheckEnd::Stopped, _) | (_, None) => {}
    }

    unsafe_files
}

/// Removes the settings that stop PHPUnit after the first failure.
pub(crate) fn remove_stops(configuration: &str) -> String {
    STOP_ISSUES.iter().fold(configuration.to_string(), |configuration, issue| {
        configuration.replacen(&format!(" stopOn{issue}=\"true\""), "", 1)
    })
}

/// Decides the verdict from the end of the PHPUnit process and from the report of the runtime.
pub(crate) fn classify(
    end: ProcessEnd,
    report: Option<MutantReport>,
    stop: &Stop,
    early_end: Option<&EarlyEnd>,
    read_output: impl FnOnce() -> String,
) -> MutantStatus {
    match (end, report) {
        (ProcessEnd::TimedOut, _) => MutantStatus::TimedOut {
            test: match stop {
                Stop::InTest(test) => Some(test.clone()),
                Stop::BeforeTests | Stop::AfterTest => None,
            },
        },
        (ProcessEnd::Exited(0), Some(MutantReport { tests: 0, .. })) => {
            MutantStatus::Error { message: "PHPUnit did not run any test.".to_string() }
        }
        (ProcessEnd::Exited(0), Some(_)) => MutantStatus::Survived,
        (ProcessEnd::Exited(1 | 2), Some(MutantReport { defect, .. })) => MutantStatus::Killed { test: defect },
        (end, _) => MutantStatus::Error { message: find_error(&read_output(), end, stop, early_end) },
    }
}

/// Selects the next fast tests that have no file in common with each other and with the first ones.
pub(crate) fn select_others<'run, 'selection>(
    first: &Selection<'run>,
    next: impl Iterator<Item = &'selection Selection<'run>>,
) -> Vec<Selection<'run>>
where
    'run: 'selection,
{
    let mut others: Vec<Selection<'run>> = Vec::new();
    for selection in next.filter(|selection| !selection.is_serial) {
        let is_known = |other: &Selection<'run>| selection.files.iter().any(|file| other.files.contains(file));
        if !is_known(first) && !others.iter().any(is_known) {
            others.push(selection.clone());
        }

        if others.len() == PREPARED_ATTEMPTS - 1 {
            break;
        }
    }

    others
}

/// Returns the test with the issue that the runtime reports. The issue is the reason only if PHPUnit exits because of it.
pub(crate) fn get_issue_test(end: ProcessEnd, report: &MutantReport) -> Option<String> {
    report.test.clone().filter(|_| end == ProcessEnd::Exited(1))
}

/// Finds the first line of the output that reports a fatal error, or else the first one that reports an error, or else the
/// first one that is not a part of the output that PHPUnit always has. Without a fatal error, a signal is the reason.
///
/// If PHP reports that the code exits, no line of the output is a fatal error. PHPUnit 12 and later then replace the exit
/// code in a test, so the message has the test in place of the code.
fn find_error(output: &str, end: ProcessEnd, stop: &Stop, early_end: Option<&EarlyEnd>) -> String {
    let has_exited = early_end.is_some_and(|early_end| early_end.fatal_error.is_none());
    let lines = || {
        output
            .lines()
            .map(str::trim)
            .filter(|line| !is_usual_output(line))
            .filter(|line| !has_exited || !line.contains(PREMATURE_END))
    };
    let find = |text: &str| lines().find(|line| line.contains(text));

    if !has_exited && let Some(line) = find(FATAL_ERROR) {
        return line.trim_start_matches('.').to_string();
    }

    if let Some(message) = early_end.and_then(|early_end| early_end.fatal_error.as_ref()) {
        return format!("{FATAL_ERROR}{}", message.lines().next().unwrap_or_default());
    }

    match end {
        ProcessEnd::Killed(Some(signal)) => format!("PHP stopped with the signal {signal}."),
        ProcessEnd::Killed(None) | ProcessEnd::TimedOut => "A signal stopped PHP.".to_string(),
        ProcessEnd::Exited(code) => {
            find("rror: ").or_else(|| lines().next()).map(str::to_string).unwrap_or_else(|| match stop {
                Stop::InTest(test) if has_exited && code == PREMATURE_EXIT_CODE => {
                    format!("PHP exited in the test `{test}`.")
                }
                _ => format!("PHP stopped with the exit code {code}."),
            })
        }
    }
}

/// Determines whether PHPUnit writes a line also if nothing is wrong: the header, or the progress of the tests.
fn is_usual_output(line: &str) -> bool {
    const HEADERS: [&str; 4] = ["PHPUnit ", "Runtime: ", "Configuration: ", "Random Seed: "];

    HEADERS.iter().any(|header| line.starts_with(header))
        || line
            .split_whitespace()
            .next()
            .is_none_or(|results| results.bytes().all(|result| b".DEFINRSW".contains(&result)))
}

/// Adds the test files to the PHPUnit configuration for the mutants.
pub(crate) fn create_phpunit_configuration(configuration: &str, files: &[&Path]) -> String {
    let mut elements = String::new();
    for file in files {
        let file = file.to_string_lossy().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        elements.push_str("<file>");
        elements.push_str(&file);
        elements.push_str("</file>");
    }

    configuration.replacen(TEST_FILES_PLACEHOLDER, &elements, 1)
}

fn apply_mutant(file: &File, mutant: &Mutant) -> Vec<u8> {
    let mut editor = TextEditor::new(&file.contents);
    editor.apply_batch(mutant.edits.clone(), None::<fn(&[u8]) -> bool>);

    editor.finish()
}

fn is_empty(directory: &Path) -> bool {
    std::fs::read_dir(directory).is_ok_and(|mut entries| entries.next().is_none())
}

/// Deletes a directory, with the subdirectories that a test has made unreadable.
pub(crate) fn remove_directory(path: &Path) -> std::io::Result<()> {
    std::fs::remove_dir_all(path).or_else(|_| {
        make_accessible(path)?;

        std::fs::remove_dir_all(path)
    })
}

#[cfg(unix)]
pub(crate) fn make_accessible(directory: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    std::fs::set_permissions(directory, std::fs::Permissions::from_mode(0o700))?;
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            make_accessible(&entry.path())?;
        }
    }

    Ok(())
}

#[cfg(not(unix))]
pub(crate) fn make_accessible(_directory: &Path) -> std::io::Result<()> {
    Ok(())
}

fn create_directory(path: &Path) -> Result<(), RunnerError> {
    std::fs::create_dir_all(path).map_err(|source| RunnerError::File { path: path.to_path_buf(), source })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::path::Path;
    use std::path::PathBuf;
    use std::time::Duration;

    use pretty_assertions::assert_eq;

    use crate::baseline::Baseline;
    use crate::load::Delay;
    use crate::mutant_run::CheckEnd;
    use crate::mutant_run::Confirmation;
    use crate::mutant_run::MutantReport;
    use crate::mutant_run::MutantStatus;
    use crate::mutant_run::ProcessEnd;
    use crate::mutant_run::TestResult;
    use crate::mutant_run::TimeLimit;
    use crate::mutant_run::UnsafeFiles;
    use crate::mutant_run::classify;
    use crate::mutant_run::confirm;
    use crate::mutant_run::create_phpunit_configuration;
    use crate::mutant_run::find_unsafe_files;
    use crate::mutant_run::get_issue_test;
    use crate::mutant_run::join_results;
    use crate::mutant_run::remove_stops;
    use crate::mutant_run::select_others;
    use crate::mutant_run::select_proof;
    use crate::progress::EarlyEnd;
    use crate::progress::Overrun;
    use crate::progress::Stop;
    use crate::reach::Test;
    use crate::reach::TestStatus;
    use crate::selection::Selector;
    use crate::serial::SerialFiles;
    use crate::serial::SerialReason;

    fn report(tests: usize, defect: Option<&str>) -> Option<MutantReport> {
        Some(MutantReport { tests, defect: defect.map(str::to_string), test: None })
    }

    fn error(message: &str) -> MutantStatus {
        MutantStatus::Error { message: message.to_string() }
    }

    #[test]
    fn verdict_comes_from_the_exit_code_and_the_report() {
        let no_test = Stop::AfterTest;
        let no_output = || panic!("the output is not needed");

        assert_eq!(classify(ProcessEnd::Exited(0), report(3, None), &no_test, None, no_output), MutantStatus::Survived);
        assert_eq!(
            classify(ProcessEnd::Exited(0), report(0, None), &no_test, None, no_output),
            error("PHPUnit did not run any test.")
        );
        assert_eq!(
            classify(ProcessEnd::TimedOut, None, &Stop::BeforeTests, None, no_output),
            MutantStatus::TimedOut { test: None }
        );
        let hanging_test = Stop::InTest("T::b".to_string());
        assert_eq!(
            classify(ProcessEnd::TimedOut, report(1, Some("T::a")), &hanging_test, None, no_output),
            MutantStatus::TimedOut { test: Some("T::b".to_string()) }
        );

        for code in [1, 2] {
            assert_eq!(
                classify(ProcessEnd::Exited(code), report(3, Some("T::a")), &no_test, None, no_output),
                MutantStatus::Killed { test: Some("T::a".to_string()) }
            );
            assert_eq!(
                classify(ProcessEnd::Exited(code), report(0, None), &no_test, None, no_output),
                MutantStatus::Killed { test: None }
            );
        }
    }

    #[test]
    fn issue_has_a_test_only_if_phpunit_exits_because_of_it() {
        let report: MutantReport = serde_json::from_str(r#"{"tests":1,"defect":null,"test":"T::a"}"#).unwrap();

        assert_eq!(get_issue_test(ProcessEnd::Exited(1), &report), Some("T::a".to_string()));
        assert_eq!(get_issue_test(ProcessEnd::Exited(2), &report), None);
    }

    #[test]
    fn verdict_is_an_error_when_php_stops_early() {
        let output = || {
            "PHPUnit 13.1.14 by Sebastian Bergmann and contributors.\n\n.\nPHP Fatal error:  Oops in a.php\nFatal error: Oops in a.php\n"
                .to_string()
        };

        assert_eq!(
            classify(ProcessEnd::Exited(255), None, &Stop::BeforeTests, None, output),
            error("PHP Fatal error:  Oops in a.php")
        );
        assert_eq!(
            classify(ProcessEnd::Exited(2), None, &Stop::BeforeTests, None, output),
            error("PHP Fatal error:  Oops in a.php")
        );
        assert_eq!(
            classify(ProcessEnd::Exited(255), report(3, None), &Stop::BeforeTests, None, output),
            error("PHP Fatal error:  Oops in a.php")
        );
        assert_eq!(
            classify(ProcessEnd::Exited(0), None, &Stop::BeforeTests, None, || "\n bye \n".to_string()),
            error("bye")
        );
        assert_eq!(
            classify(ProcessEnd::Exited(9), None, &Stop::BeforeTests, None, String::new),
            error("PHP stopped with the exit code 9.")
        );
        assert_eq!(
            classify(ProcessEnd::Killed(Some(9)), None, &Stop::BeforeTests, None, String::new),
            error("PHP stopped with the signal 9.")
        );
    }

    #[test]
    fn error_without_a_message_has_the_signal_or_the_exit_code() {
        let output = || {
            "PHPUnit 13.1.14 by Sebastian Bergmann and contributors.\n\nRuntime:       PHP 8.4.27\nConfiguration: /app/phpunit.xml\nRandom Seed:   1766480000\n\n..S.   63 / 100 ( 63%)\n"
                .to_string()
        };
        let with = |line: &'static str| move || [output(), line.to_string()].concat();

        assert_eq!(
            classify(ProcessEnd::Killed(Some(11)), None, &Stop::BeforeTests, None, output),
            error("PHP stopped with the signal 11.")
        );
        assert_eq!(
            classify(ProcessEnd::Killed(None), None, &Stop::BeforeTests, None, output),
            error("A signal stopped PHP.")
        );
        assert_eq!(
            classify(ProcessEnd::Exited(255), None, &Stop::BeforeTests, None, output),
            error("PHP stopped with the exit code 255.")
        );
        assert_eq!(classify(ProcessEnd::Exited(255), None, &Stop::BeforeTests, None, with("Oops\n")), error("Oops"));
        assert_eq!(
            classify(ProcessEnd::Killed(Some(6)), None, &Stop::BeforeTests, None, with("..PHP Fatal error:  Oops\n")),
            error("PHP Fatal error:  Oops")
        );
    }

    #[test]
    fn php_tells_if_it_stops_because_of_an_exit_or_of_a_fatal_error() {
        let in_test = Stop::InTest("T::a".to_string());
        let judge = |code, stop: &Stop, early_end: &EarlyEnd, output: &str| {
            classify(ProcessEnd::Exited(code), None, stop, Some(early_end), || output.to_string())
        };
        let premature = "..\nFatal error: Premature end of PHP process when running T::a.\n";
        let exit = EarlyEnd::default();

        assert_eq!(judge(2, &in_test, &exit, premature), error("PHP exited in the test `T::a`."));
        assert_eq!(judge(3, &in_test, &exit, ""), error("PHP stopped with the exit code 3."));
        assert_eq!(judge(2, &Stop::BeforeTests, &exit, ""), error("PHP stopped with the exit code 2."));
        assert_eq!(judge(0, &in_test, &exit, "Fatal error: is a text"), error("Fatal error: is a text"));

        let fatal = EarlyEnd { fatal_error: Some("Oops\n#0 {main}".to_string()), ..EarlyEnd::default() };
        assert_eq!(judge(255, &in_test, &fatal, "Fatal error: Oops in a.php"), error("Fatal error: Oops in a.php"));
        assert_eq!(judge(255, &in_test, &fatal, ""), error("Fatal error: Oops"));
    }

    #[test]
    fn time_limit_has_a_factor_and_a_floor() {
        let limit = |factor| TimeLimit { factor, floor: Duration::from_secs(2) };

        assert_eq!(limit(3.0).get(Duration::from_millis(100)), Duration::from_secs(2));
        assert_eq!(limit(3.0).get(Duration::from_secs(1)), Duration::from_secs(3));
        assert_eq!(limit(0.5).get(Duration::from_secs(8)), Duration::from_secs(4));
        assert_eq!(limit(f64::MAX).get(Duration::from_secs(8)), Duration::MAX);
    }

    #[test]
    fn phpunit_configuration_lists_the_test_files() {
        assert_eq!(
            create_phpunit_configuration("<a><!--tests--></a>", &[Path::new("/b.php"), Path::new("/a & <b>.php")]),
            "<a><file>/b.php</file><file>/a &amp; &lt;b&gt;.php</file></a>"
        );
    }

    fn killed(test: &str) -> MutantStatus {
        MutantStatus::Killed { test: Some(test.to_string()) }
    }

    fn result(status: MutantStatus) -> TestResult {
        TestResult {
            status,
            executed_tests: Some(1),
            stop: Stop::AfterTest,
            issue_test: None,
            overrun: None,
            needed_delay: Delay::NONE,
        }
    }

    fn confirm_with(first: MutantStatus, results: &[MutantStatus]) -> (MutantStatus, Vec<Confirmation>) {
        let mut results = results.iter();
        let mut steps = Vec::new();
        let confirmed = confirm(result(first), |step| {
            steps.push(step.clone());

            results.next().map(|status| result(status.clone())).ok_or(())
        });

        (confirmed.unwrap().status, steps)
    }

    #[test]
    fn kill_needs_a_test_that_passes_without_the_mutant() {
        use Confirmation::*;

        let original = |test: &str| Original(Some(test.to_string()));

        assert_eq!(confirm_with(MutantStatus::Survived, &[]), (MutantStatus::Survived, vec![]));
        assert_eq!(confirm_with(killed("T::a"), &[MutantStatus::Survived]), (killed("T::a"), vec![original("T::a")]));
        assert_eq!(confirm_with(error("Oops"), &[MutantStatus::Survived]), (error("Oops"), vec![Original(None)]));

        assert_eq!(
            confirm_with(killed("T::a"), &[killed("T::a"), MutantStatus::Survived]),
            (MutantStatus::Survived, vec![original("T::a"), Mutant])
        );
        assert_eq!(
            confirm_with(killed("T::a"), &[killed("T::a"), killed("T::b"), MutantStatus::Survived]),
            (killed("T::b"), vec![original("T::a"), Mutant, original("T::b")])
        );
    }

    #[test]
    fn mutant_is_unstable_when_the_test_never_passes_without_it() {
        let timed_out = MutantStatus::TimedOut { test: Some("T::a".to_string()) };
        let failures = [killed("T::a"), killed("T::a"), killed("T::a"), timed_out];
        let (status, steps) = confirm_with(killed("T::a"), &failures);

        assert_eq!((status, steps.len()), (MutantStatus::Unstable { test: Some("T::a".to_string()) }, 4));
    }

    #[test]
    fn proof_of_a_failure_is_the_test_alone_if_this_is_faster() {
        let tests = [("T::a", 400), ("T::b", 100), ("T::c", 50)].map(|(id, milliseconds)| Test {
            id: id.to_string(),
            file: PathBuf::from("/T.php"),
            class: Some("T".to_string()),
            method: Some(id[3..].to_string()),
            depends: Vec::new(),
            duration: Duration::from_millis(milliseconds),
            cpu_time: Duration::from_millis(milliseconds),
            status: TestStatus::Passed,
            leaves_files: false,
        });
        let selector = Selector::new(&tests);
        let selection = selector.create_unfiltered(vec![Path::new("/T.php")], false);
        let select = |baseline: &Baseline, status: MutantStatus, stop: Stop, startup| {
            let result = TestResult {
                status,
                executed_tests: None,
                stop,
                issue_test: None,
                overrun: None,
                needed_delay: Delay::NONE,
            };

            select_proof(&selector, baseline, &selection, &result, Duration::from_millis(startup))
                .map(|selection| selection.tests)
        };
        let in_test = |test: &str| Stop::InTest(test.to_string());

        let mut baseline = Baseline::default();
        assert_eq!(select(&baseline, killed("T::b"), Stop::AfterTest, 100), Some(vec![1]));
        assert_eq!(select(&baseline, killed("T::b"), Stop::AfterTest, 350), None);
        assert_eq!(select(&baseline, killed("T::a"), Stop::AfterTest, 0), None);
        assert_eq!(select(&baseline, killed("?"), Stop::AfterTest, 0), None);
        assert_eq!(select(&baseline, MutantStatus::Killed { test: None }, Stop::AfterTest, 0), None);
        assert_eq!(select(&baseline, error("Oops"), in_test("T::c"), 100), Some(vec![2]));
        assert_eq!(select(&baseline, error("Oops"), Stop::BeforeTests, 0), None);
        assert_eq!(select(&baseline, error("Oops"), Stop::AfterTest, 0), None);
        let timed_out = MutantStatus::TimedOut { test: Some("T::b".to_string()) };
        assert_eq!(select(&baseline, timed_out, in_test("T::b"), 0), None);

        baseline.add_passed(&[0]);
        assert_eq!(select(&baseline, error("Oops"), Stop::BeforeTests, 0), Some(vec![0]));
        baseline.add_passed(&[1]);
        assert_eq!(select(&baseline, killed("T::b"), Stop::AfterTest, 350), Some(vec![1]));
        baseline.add_failed(&[2]);
        assert_eq!(select(&baseline, killed("T::c"), Stop::AfterTest, 0), None);
        baseline.add_passed(&[0, 1]);
        assert_eq!(select(&baseline, killed("T::b"), Stop::AfterTest, 0), None);
    }

    const CHECK_EVENTS: &str =
        "{\"test\":\"/A.php::a\"}\n{\"failed\":\"/A.php::a\"}\n\"between\"\n{\"test\":\"/B.php::a\"}\n";

    fn find_unsafe(events: &str, end: CheckEnd) -> UnsafeFiles {
        let files = ["/A.php", "/B.php", "/C.php"].map(Path::new);

        find_unsafe_files(events, &files, end, |test| files.iter().copied().find(|file| file.starts_with(&test[..6])))
    }

    fn failure(file: &str) -> (PathBuf, SerialReason) {
        (PathBuf::from(file), SerialReason::FailsInParallel { test: format!("{file}::a") })
    }

    fn not_checked(file: &str) -> (PathBuf, SerialReason) {
        (PathBuf::from(file), SerialReason::NotChecked)
    }

    #[test]
    fn parallel_check_finds_the_files_of_the_tests_that_fail() {
        let find = |events: &str| find_unsafe(events, CheckEnd::Exited).into_files();

        assert_eq!(find(&format!("{CHECK_EVENTS}\"finished\"\n")), SerialFiles::from([failure("/A.php")]));
        assert_eq!(
            find(CHECK_EVENTS),
            SerialFiles::from([failure("/A.php"), failure("/B.php"), not_checked("/C.php")])
        );
        assert_eq!(find("").len(), 3);
    }

    #[test]
    fn a_time_limit_of_the_parallel_check_is_not_a_failure() {
        let result = find_unsafe(CHECK_EVENTS, CheckEnd::TimedOut);
        assert_eq!(result.failed, SerialFiles::from([failure("/A.php")]));
        assert_eq!(result.unfinished, SerialFiles::from([failure("/B.php"), not_checked("/C.php")]));

        let result = find_unsafe(CHECK_EVENTS, CheckEnd::Exited);
        assert_eq!(result.failed, SerialFiles::from([failure("/A.php"), failure("/B.php")]));
        assert_eq!(result.unfinished, SerialFiles::from([not_checked("/C.php")]));
    }

    #[test]
    fn a_stopped_process_of_the_parallel_check_does_not_hide_the_failure_of_the_other_one() {
        let stopped = find_unsafe(CHECK_EVENTS, CheckEnd::Stopped);
        assert_eq!(stopped.failed, SerialFiles::from([failure("/A.php")]));
        assert_eq!(stopped.unfinished, SerialFiles::from([not_checked("/B.php"), not_checked("/C.php")]));

        let timed_out = find_unsafe(CHECK_EVENTS, CheckEnd::TimedOut);
        for results in [[stopped.clone(), timed_out.clone()], [timed_out, stopped]] {
            let mut files = UnsafeFiles::default();
            for result in results {
                files.add(result);
            }

            assert_eq!(
                files.into_files(),
                SerialFiles::from([failure("/A.php"), failure("/B.php"), not_checked("/C.php")])
            );
        }
    }

    #[test]
    fn the_parallel_check_has_no_other_run_if_one_process_needs_too_much_cpu_time() {
        let end = |overrun| TestResult { overrun, ..result(MutantStatus::Survived) };
        let join = |first, second| join_results(end(first), end(second)).overrun;
        let (certain, waiting, unknown) = (Some(Overrun::Certain), Some(Overrun::Waiting), Some(Overrun::Unknown));

        assert_eq!(join(None, None), None);
        assert_eq!(join(None, waiting), waiting);
        assert_eq!(join(unknown, waiting), waiting);
        assert_eq!(join(waiting, certain), certain);
    }

    #[test]
    fn parallel_check_does_not_stop_at_a_failure() {
        assert_eq!(
            remove_stops(r#"<phpunit stopOnError="true" stopOnFailure="true" stopOnRisky="true" colors="true">"#),
            r#"<phpunit colors="true">"#
        );
    }

    #[test]
    fn other_fast_tests_have_their_own_files() {
        let selector = Selector::new(&[]);
        let select = |files: Vec<&'static str>, is_serial| {
            selector.create_unfiltered(files.into_iter().map(Path::new).collect(), is_serial)
        };
        let next = [
            select(vec!["/A.php", "/B.php"], false),
            select(vec!["/C.php"], true),
            select(vec!["/D.php"], false),
            select(vec!["/D.php", "/E.php"], false),
            select(vec!["/F.php"], false),
            select(vec!["/G.php"], false),
        ];
        let others = select_others(&select(vec!["/A.php"], false), next.iter());

        assert_eq!(
            others.iter().map(|selection| selection.files.clone()).collect::<Vec<_>>(),
            [vec![Path::new("/D.php")], vec![Path::new("/F.php")]]
        );
    }
}
