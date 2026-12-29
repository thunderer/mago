//! Verdicts of the mutants.
//!
//! Each mutant that static analysis does not kill runs against the tests that reach it.

use std::collections::BTreeMap;

use serde::Serialize;

use mago_mutant_judge::judge::StaticJudgement;
use mago_mutant_runner::discovery::TestSettings;
use mago_mutant_runner::mutant_run::MutantRun;
use mago_mutant_runner::mutant_run::MutantStatus;
use mago_mutant_runner::mutant_run::ProcessReason;
use mago_mutant_runner::mutant_run::run;

use crate::error::MutationError;
use crate::first_run::FirstRunReport;
use crate::first_run::is_decided;
use crate::metrics::Metrics;
use crate::metrics::VerdictCounts;
use crate::progress::RunProgress;
use crate::safety::SafetySummary;

/// The verdict on a mutant.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Verdict {
    KilledByTests,
    KilledByAnalyzer,
    Survived,
    TimedOut,
    /// The tests also fail without the mutant, so there is no verdict.
    Unstable,
    Error,
    NotCovered,
}

/// The verdict on a mutant, with the reason for it.
#[derive(Debug, Clone, Serialize)]
pub struct VerdictEntry {
    pub status: Verdict,
    /// The first test that failed, or the test that did not finish in time, or the test that also fails without the mutant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test: Option<String>,
    /// The first line of the output that reports the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The number of tests that run if the mutant survives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected_tests: Option<usize>,
}

/// The verdicts on all mutants.
#[derive(Debug)]
pub(crate) struct VerdictReport {
    /// The verdict on each mutant, by the position of its file and its position in the file.
    pub mutants: Vec<Vec<VerdictEntry>>,
    pub summary: VerdictSummary,
}

#[derive(Debug, Serialize)]
pub struct VerdictSummary {
    #[serde(flatten)]
    pub counts: VerdictCounts,
    #[serde(flatten)]
    metrics: Metrics,
    pub threads: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub safety: Option<SafetySummary>,
}

/// Runs the tests against the mutants that `judgement` does not decide, and gives a verdict on every mutant.
///
/// `first_run` is `None` if static analysis kills every mutant.
///
/// # Errors
///
/// Returns a [`MutationError`] if the test runner fails.
pub(crate) fn run_mutants(
    test_settings: &TestSettings,
    threads: usize,
    first_run: Option<&FirstRunReport<'_>>,
    judgement: Option<&StaticJudgement>,
    mutants_per_file: &[usize],
) -> Result<VerdictReport, MutationError> {
    let runs = match first_run {
        Some(FirstRunReport { run_directory, sources, first_run }) => {
            let progress = RunProgress::new(
                sources
                    .iter()
                    .enumerate()
                    .flat_map(|(source, mutated)| (0..mutated.mutants.len()).map(move |mutant| (source, mutant)))
                    .filter(|&(source, mutant)| first_run.get_reach(source, mutant).is_covered())
                    .count(),
            );
            let runs = run(test_settings, threads, first_run, sources, run_directory, |event| {
                progress.update(event);
            });
            drop(progress);

            Some(runs.map_err(|error| MutationError::Invalid(error.to_string()))?)
        }
        None => None,
    };

    for warning in runs.iter().flat_map(|runs| &runs.warnings) {
        tracing::warn!(
            "A PHP process that waits with PHPUnit in memory does not work, so some mutants had their own PHP process. {warning}"
        );
    }

    let mut own_processes: BTreeMap<ProcessReason, usize> = BTreeMap::new();
    for reason in runs.iter().flat_map(|runs| runs.mutants.iter().flatten()).filter_map(|run| run.own_process) {
        *own_processes.entry(reason).or_default() += 1;
    }

    for (reason, count) in own_processes {
        tracing::info!("{count} mutants had their own PHP process in place of a child process: {}.", reason.as_str());
    }

    let (runs, safety) = runs.map_or_else(Default::default, |runs| {
        let serial_mutants = runs.mutants.iter().flatten().filter(|run| run.is_serial).count();

        (runs.mutants, Some((runs.serial_files, serial_mutants, runs.leftovers)))
    });
    let mut runs = runs.into_iter();
    let mutants: Vec<Vec<VerdictEntry>> = mutants_per_file
        .iter()
        .enumerate()
        .map(|(file, &count)| {
            let mut runs = runs.next().unwrap_or_default().into_iter();

            (0..count)
                .filter_map(|mutant| {
                    if is_decided(judgement, file, mutant) {
                        Some(VerdictEntry::new(Verdict::KilledByAnalyzer))
                    } else {
                        runs.next().map(VerdictEntry::from_run)
                    }
                })
                .collect()
        })
        .collect();

    let safety = safety.map(|(serial_files, serial_mutants, leftovers)| {
        if let Some(error) = &leftovers.error {
            tracing::warn!("Failed to move a file that a test left in the project: {error}");
        }

        let workspace = &test_settings.directory;

        SafetySummary::new(workspace, &serial_files, serial_mutants, &leftovers)
    });
    if let Some(safety) = &safety {
        safety.report_leftovers();
    }

    let summary = VerdictSummary { safety, ..VerdictSummary::new(&mutants, threads) };

    Ok(VerdictReport { mutants, summary })
}

/// Checks if there is a mutant that `judgement` does not decide.
#[must_use]
pub fn has_survivors(judgement: Option<&StaticJudgement>, mutants_per_file: &[usize]) -> bool {
    mutants_per_file
        .iter()
        .enumerate()
        .any(|(file, &count)| (0..count).any(|mutant| !is_decided(judgement, file, mutant)))
}

impl VerdictEntry {
    #[must_use]
    pub fn new(status: Verdict) -> Self {
        Self { status, test: None, error: None, selected_tests: None }
    }

    fn from_run(run: MutantRun) -> Self {
        let MutantRun { status, selected_tests, issue_test, .. } = run;
        let is_tested = status != MutantStatus::NotCovered;
        let (status, test, error) = match status {
            MutantStatus::Killed { test } => (Verdict::KilledByTests, test, None),
            MutantStatus::Survived => (Verdict::Survived, None, None),
            MutantStatus::TimedOut { test } => (Verdict::TimedOut, test, None),
            MutantStatus::Unstable { test } => (Verdict::Unstable, test, None),
            MutantStatus::Error { message } => (Verdict::Error, None, Some(message)),
            MutantStatus::NotCovered => (Verdict::NotCovered, None, None),
        };
        let test = test.or(issue_test);

        Self { status, test, error, selected_tests: is_tested.then_some(selected_tests) }
    }
}

impl VerdictSummary {
    #[must_use]
    pub fn new(mutants: &[Vec<VerdictEntry>], threads: usize) -> Self {
        let counts = VerdictCounts::new(mutants.iter().flatten().map(|entry| entry.status));

        Self { counts, metrics: Metrics::new(counts), threads, safety: None }
    }
}

impl std::fmt::Display for VerdictSummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let VerdictCounts { killed_by_tests, killed_by_analyzer, survived, timed_out, unstable, errors, not_covered } =
            self.counts;
        let Metrics { mutation_coverage, test_strength } = self.metrics;

        writeln!(f, "\nKilled by tests: {killed_by_tests}")?;
        writeln!(f, "Killed by the analyzer: {killed_by_analyzer}")?;
        writeln!(f, "Survived: {survived}")?;
        writeln!(f, "Timed out: {timed_out}")?;
        if unstable > 0 {
            writeln!(f, "Unstable (the tests also fail without the mutant): {unstable}")?;
        }

        writeln!(f, "Errors: {errors}")?;
        writeln!(f, "Not covered: {not_covered}")?;
        writeln!(f, "\nMutation coverage: {mutation_coverage}%")?;
        writeln!(f, "Test strength: {test_strength}%")
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn summary_separates_the_mutants_that_need_no_tests() {
        let entry = VerdictEntry::new;
        let entries = vec![vec![
            entry(Verdict::KilledByTests),
            entry(Verdict::Survived),
            entry(Verdict::Survived),
            entry(Verdict::NotCovered),
            entry(Verdict::NotCovered),
        ]];
        let summary = VerdictSummary::new(&entries, 1);

        assert_eq!((summary.counts.survived, summary.counts.not_covered), (2, 2));
        assert_eq!((summary.metrics.mutation_coverage, summary.metrics.test_strength), (20.0, 33.33));

        let text = summary.to_string();
        assert!(text.contains("\nSurvived: 2\n") && text.contains("\nNot covered: 2\n"), "{text}");
    }

    #[test]
    fn a_mutant_without_a_test_has_no_number_of_tests() {
        let entry = VerdictEntry::from_run(MutantRun {
            status: MutantStatus::NotCovered,
            selected_tests: 0,
            own_process: None,
            is_serial: false,
            issue_test: None,
        });

        assert_eq!(serde_json::to_value(entry).unwrap(), serde_json::json!({ "status": "not-covered" }));
    }
}
