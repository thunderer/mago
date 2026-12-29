//! Work before the tests of the mutants.
//!
//! The static judge and the first run of the tests do not need each other, so they work at the same time. The first run has
//! probes for all mutants, because the judge has not decided yet which of them survive.

use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::time::Duration;

use mago_mutant_judge::judge::StaticJudgement;
use mago_mutant_runner::discovery::TestSettings;
use mago_mutant_runner::first_run::ProbedSources;
use mago_mutant_runner::first_run::run;
use mago_mutant_runner::run_directory::RunDirectory;
use mago_mutator::mutated_file::MutatedFile;
use mago_orchestrator::OrchestratorError;
use mago_syntax::settings::ParserSettings;

use crate::error::MutationError;
use crate::first_run::FirstRunReport;
use crate::first_run::create_error;
use crate::first_run::get_survivors;
use crate::progress::Phase;
use crate::verdict::has_survivors;

const TIME_LIMIT: Duration = Duration::from_mins(30);

/// The results of the static judge and of the first run.
#[derive(Debug)]
pub struct Preparation<'files> {
    pub judgement: Option<StaticJudgement>,
    /// The first run, or `None` if static analysis kills every mutant.
    pub first_run: Option<FirstRunReport<'files>>,
}

/// Runs `judge` and the first run of the tests at the same time.
///
/// The first run stops if the judge fails, or if no mutant survives.
///
/// # Errors
///
/// Returns a [`MutationError`] if the judge fails, or if the tests do not pass without mutants.
pub fn prepare<'files>(
    test_settings: &TestSettings,
    parser_settings: ParserSettings,
    mutated_files: &'files [MutatedFile],
    judge: impl FnOnce() -> Result<Option<StaticJudgement>, OrchestratorError>,
) -> Result<Preparation<'files>, MutationError> {
    let run_directory = RunDirectory::create().map_err(create_error)?;
    let sources = ProbedSources::create(parser_settings, &get_survivors(mutated_files, None), &run_directory)
        .map_err(create_error)?;

    let mutants_per_file: Vec<usize> = mutated_files.iter().map(|file| file.result.mutants.len()).collect();
    let is_cancelled = AtomicBool::new(false);
    let (judgement, first_run) = std::thread::scope(|scope| {
        let first_run = scope.spawn(|| {
            let _phase = Phase::start("🧪 First run");

            run(test_settings, sources, TIME_LIMIT, &is_cancelled, &run_directory)
        });

        let judgement = judge();
        let has_mutants = |judgement: &Option<StaticJudgement>| has_survivors(judgement.as_ref(), &mutants_per_file);
        if !judgement.as_ref().is_ok_and(has_mutants) {
            is_cancelled.store(true, Ordering::Relaxed);
        }

        (judgement, first_run.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
    });

    let judgement = judgement?;
    if is_cancelled.into_inner() {
        return Ok(Preparation { judgement, first_run: None });
    }

    let first_run = first_run
        .map_err(create_error)?
        .map(|first_run| FirstRunReport::new(run_directory, mutated_files, judgement.as_ref(), first_run));

    Ok(Preparation { judgement, first_run })
}
