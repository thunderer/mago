//! First run of the test suite.
//!
//! The tests run once against the original code, with probes at the statements and branches that contain a mutant.
//! The probes tell which tests reach which mutants. A mutant that no test reaches cannot be killed.

use mago_mutant_judge::judge::StaticJudgement;
use mago_mutant_runner::error::RunnerError;
use mago_mutant_runner::first_run::FirstRun;
use mago_mutant_runner::first_run::MutatedSource;
use mago_mutant_runner::run_directory::RunDirectory;
use mago_mutator::mutated_file::MutatedFile;

use crate::error::MutationError;

/// The first run, with the reach of each mutant that the static judge does not kill.
#[derive(Debug)]
pub struct FirstRunReport<'files> {
    pub run_directory: RunDirectory,
    /// The files, with the mutants that static analysis does not kill.
    pub sources: Vec<MutatedSource<'files>>,
    pub first_run: FirstRun,
}

impl<'files> FirstRunReport<'files> {
    /// Creates the report on the mutants that `judgement` does not decide, from a first run with probes for all mutants.
    #[must_use]
    pub fn new(
        run_directory: RunDirectory,
        mutated_files: &'files [MutatedFile],
        judgement: Option<&StaticJudgement>,
        mut first_run: FirstRun,
    ) -> Self {
        first_run.retain_mutants(|file, mutant| !is_decided(judgement, file, mutant));

        let sources = get_survivors(mutated_files, judgement);

        Self { run_directory, sources, first_run }
    }
}

/// Returns the files, with the mutants that `judgement` does not decide.
#[must_use]
pub fn get_survivors<'files>(
    mutated_files: &'files [MutatedFile],
    judgement: Option<&StaticJudgement>,
) -> Vec<MutatedSource<'files>> {
    mutated_files
        .iter()
        .enumerate()
        .map(|(file_index, mutated_file)| MutatedSource {
            file: &mutated_file.file,
            mutants: mutated_file
                .result
                .mutants
                .iter()
                .enumerate()
                .filter(|&(index, _)| !is_decided(judgement, file_index, index))
                .map(|(_, mutant)| mutant)
                .collect(),
        })
        .collect()
}

/// Checks if `judgement` kills a mutant.
#[must_use]
pub fn is_decided(judgement: Option<&StaticJudgement>, file: usize, mutant: usize) -> bool {
    judgement.is_some_and(|judgement| judgement.kills[file][mutant].is_some())
}

#[must_use]
pub fn create_error(error: RunnerError) -> MutationError {
    MutationError::Invalid(error.to_string())
}
