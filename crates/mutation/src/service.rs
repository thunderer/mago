//! The pipeline of a mutation testing run.

use std::sync::Arc;
use std::time::Instant;

use mago_bytes::BytesDisplay;
use mago_database::file::File;
use mago_mutant_judge::facts::AnalyzedProject;
use mago_mutant_judge::facts::ProjectFacts;
use mago_mutant_judge::hierarchy::HierarchyCheck;
use mago_mutant_judge::hierarchy::check_hierarchy;
use mago_mutant_judge::host::JudgeSettings;
use mago_mutant_judge::host::ProjectHost;
use mago_mutant_judge::judge;
use mago_mutant_judge::judge::StaticJudgement;
use mago_mutant_runner::discovery::TestSettings;
use mago_mutator::facts::Facts;
use mago_mutator::facts::NoFacts;
use mago_mutator::mutated_file::MutatedFile;
use mago_mutator::mutated_file::generate_all_with_facts;
use mago_mutator::registry::MutatorRegistry;
use mago_syntax::settings::ParserSettings;

use crate::error::MutationError;
use crate::preparation::Preparation;
use crate::preparation::prepare;
use crate::summary::Summary;
use crate::verdict::VerdictEntry;
use crate::verdict::VerdictReport;
use crate::verdict::has_survivors;
use crate::verdict::run_mutants;

/// The settings of a run.
#[derive(Debug, Clone)]
pub struct MutationSettings<'config> {
    pub judge: JudgeSettings<'config>,
    pub parser: ParserSettings,
    pub tests: TestSettings,
    /// The number of threads that test the mutants.
    pub threads: usize,
    /// Whether the mutants are tested. If not, the run only generates them.
    pub runs_tests: bool,
    /// Whether the analyzer checks the mutants of a run with tests.
    pub runs_analyzer: bool,
}

/// The progress of the generation of the mutants.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum GenerationEvent {
    /// The generation starts, for the given number of files.
    Started(usize),
    /// The mutants of one file exist.
    FileFinished,
    /// The mutants of all files exist.
    Finished,
}

/// Result of running the mutation service.
#[derive(Debug)]
pub struct MutationResult {
    pub mutated_files: Vec<MutatedFile>,
    /// The kills of the analyzer, or `None` if it did not check the mutants.
    pub judgement: Option<StaticJudgement>,
    /// The verdict on each mutant, by the position of its file and its position in the file, or `None` if the run only
    /// generates the mutants.
    pub verdicts: Option<Vec<Vec<VerdictEntry>>>,
    pub summary: Summary,
}

/// Service responsible for running the mutation testing pipeline.
pub struct MutationService<'config> {
    /// The parts of the project that depend on the configuration of the command.
    host: &'config dyn ProjectHost,

    /// The files to mutate.
    files: Vec<Arc<File>>,

    /// The mutators to use.
    registry: MutatorRegistry,

    /// The settings to configure the run.
    settings: MutationSettings<'config>,

    /// The start of the command, from which the total time counts.
    start: Instant,
}

impl<'config> MutationService<'config> {
    /// Creates a new instance of the `MutationService`.
    ///
    /// # Arguments
    ///
    /// * `host` - The parts of the project that depend on the configuration of the command.
    /// * `files` - The files to mutate.
    /// * `registry` - The mutators to use.
    /// * `settings` - The settings to configure the run.
    /// * `start` - The start of the command, from which the total time counts.
    ///
    /// # Returns
    ///
    /// A new `MutationService` instance.
    #[must_use]
    pub fn new(
        host: &'config dyn ProjectHost,
        files: Vec<Arc<File>>,
        registry: MutatorRegistry,
        settings: MutationSettings<'config>,
        start: Instant,
    ) -> Self {
        Self { host, files, registry, settings, start }
    }

    /// Generates the mutants, and tests them if the settings ask for it.
    ///
    /// # Arguments
    ///
    /// * `on_event` - Receives the progress of the generation, also from other threads.
    ///
    /// # Returns
    ///
    /// A `Result` containing the [`MutationResult`] with the mutants, their verdicts, and the summary, or a
    /// [`MutationError`].
    ///
    /// # Errors
    ///
    /// Returns a [`MutationError`] if the project cannot be loaded or analyzed, if the tests do not pass without
    /// mutants, or if the test runner fails.
    pub fn run(self, on_event: impl Fn(GenerationEvent) + Sync) -> Result<MutationResult, MutationError> {
        let Self { host, files, registry, settings, start } = self;

        let project = if registry.needs_facts() && !files.is_empty() {
            AnalyzedProject::create(host, &settings.judge, &files.iter().map(|file| file.id).collect())?
        } else {
            None
        };

        let facts = project.as_ref().map(ProjectFacts::new);

        on_event(GenerationEvent::Started(files.len()));
        let mut mutated_files = generate_all_with_facts(
            files,
            &registry,
            settings.judge.php_version,
            settings.parser,
            facts.as_ref().map_or(&NoFacts, |facts| facts as &dyn Facts),
            || on_event(GenerationEvent::FileFinished),
        );
        on_event(GenerationEvent::Finished);
        let hierarchy = check_hierarchy(host, &settings.judge, &mut mutated_files, project.as_ref())?;
        let mut summary = Summary::new(&mutated_files);
        let project_scan = hierarchy.and_then(|HierarchyCheck { scan, undecided, unknown_parents }| {
            summary.dropped.unknown_parent = undecided;
            summary.dropped.unknown_parent_names = unknown_parents;

            scan
        });

        for mutated_file in mutated_files.iter().filter(|mutated_file| mutated_file.has_errors) {
            tracing::warn!("Skipped `{}`, because it has parse errors.", BytesDisplay(&mutated_file.file.name));
        }

        if !settings.runs_tests {
            return Ok(MutationResult { mutated_files, judgement: None, verdicts: None, summary });
        }

        let mutants_per_file: Vec<usize> = mutated_files.iter().map(|file| file.result.mutants.len()).collect();
        let judge = || {
            settings
                .runs_analyzer
                .then(|| judge::judge(host, &settings.judge, &mutated_files, project_scan, project))
                .transpose()
        };
        let Preparation { judgement, first_run } = if has_survivors(None, &mutants_per_file) {
            prepare(&settings.tests, settings.parser, &mutated_files, judge)?
        } else {
            Preparation { judgement: judge()?, first_run: None }
        };

        let VerdictReport { mutants: verdicts, summary: verdict_summary } =
            run_mutants(&settings.tests, settings.threads, first_run.as_ref(), judgement.as_ref(), &mutants_per_file)?;
        summary.verdicts = Some(verdict_summary);
        summary.total_time_ms = Some(start.elapsed().as_millis() as u64);

        Ok(MutationResult { mutated_files, judgement, verdicts: Some(verdicts), summary })
    }
}
