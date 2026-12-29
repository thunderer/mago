//! Scores of a run.
//!
//! A mutant is detected if a test or the analyzer kills it, if the tests run out of time, or if PHP stops
//! with an error. It is covered if it is detected, survived, or unstable.

use serde::Serialize;

use crate::error::MutationError;
use crate::verdict::Verdict;

const PRECISION: i32 = 2;

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Serialize)]
pub struct VerdictCounts {
    pub killed_by_tests: usize,
    pub killed_by_analyzer: usize,
    pub survived: usize,
    pub timed_out: usize,
    /// The mutants without a verdict. The scores count them as not detected.
    pub unstable: usize,
    pub errors: usize,
    pub not_covered: usize,
}

/// The scores in percent, with two decimal places.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Metrics {
    pub mutation_coverage: f64,
    pub test_strength: f64,
}

/// The lowest score with which a run succeeds, in percent.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Thresholds {
    min_mutation_coverage: Option<f64>,
}

impl VerdictCounts {
    pub fn new(verdicts: impl Iterator<Item = Verdict>) -> Self {
        let mut counts = Self::default();
        for verdict in verdicts {
            counts.add(verdict);
        }

        counts
    }

    fn add(&mut self, verdict: Verdict) {
        *match verdict {
            Verdict::KilledByTests => &mut self.killed_by_tests,
            Verdict::KilledByAnalyzer => &mut self.killed_by_analyzer,
            Verdict::Survived => &mut self.survived,
            Verdict::TimedOut => &mut self.timed_out,
            Verdict::Unstable => &mut self.unstable,
            Verdict::Error => &mut self.errors,
            Verdict::NotCovered => &mut self.not_covered,
        } += 1;
    }

    fn detected(self) -> usize {
        self.killed_by_tests + self.killed_by_analyzer + self.timed_out + self.errors
    }

    fn covered(self) -> usize {
        self.detected() + self.survived + self.unstable
    }

    /// Returns the number of mutants that the scores count.
    #[must_use]
    pub fn total(self) -> usize {
        self.covered() + self.not_covered
    }
}

impl Metrics {
    #[must_use]
    pub fn new(counts: VerdictCounts) -> Self {
        Self {
            mutation_coverage: percentage(counts.detected(), counts.total()),
            test_strength: percentage(counts.detected(), counts.covered()),
        }
    }
}

impl Thresholds {
    /// Checks the threshold if it is present. A threshold of 0 has no effect.
    ///
    /// # Errors
    ///
    /// Returns a [`MutationError`] if the threshold is not a percentage.
    pub fn new(min_mutation_coverage: Option<f64>) -> Result<Self, MutationError> {
        if min_mutation_coverage.is_some_and(|threshold| !(0.0..=100.0).contains(&threshold)) {
            return Err(MutationError::Invalid(
                "`min-mutation-coverage` must be a percentage from 0 to 100.".to_string(),
            ));
        }

        Ok(Self { min_mutation_coverage: min_mutation_coverage.filter(|&threshold| threshold > 0.0) })
    }

    /// Checks if there is no lowest score.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.min_mutation_coverage.is_none()
    }

    /// Returns a message if the mutation coverage is below its threshold.
    ///
    /// The comparison uses the score as the summary prints it, with two decimal places.
    #[must_use]
    pub fn check(self, counts: VerdictCounts) -> Option<String> {
        let threshold = self.min_mutation_coverage?;
        let score = Metrics::new(counts).mutation_coverage;

        (score < threshold).then(|| {
            format!("The mutation coverage is {score}%, but `min-mutation-coverage` requires at least {threshold}%.")
        })
    }
}

#[allow(clippy::float_arithmetic)]
fn percentage(part: usize, total: usize) -> f64 {
    if total == 0 {
        return 0.0;
    }

    let scale = 10f64.powi(PRECISION);

    (100.0 * scale * part as f64 / total as f64).round() / scale
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    fn counts(verdicts: &[(Verdict, usize)]) -> VerdictCounts {
        VerdictCounts::new(verdicts.iter().flat_map(|&(verdict, count)| std::iter::repeat_n(verdict, count)))
    }

    fn check(min_mutation_coverage: f64, counts: VerdictCounts) -> Option<String> {
        Thresholds::new(Some(min_mutation_coverage)).unwrap().check(counts)
    }

    #[test]
    fn metrics_count_each_verdict_in_its_scores() {
        let counts = counts(&[
            (Verdict::KilledByTests, 7),
            (Verdict::KilledByAnalyzer, 3),
            (Verdict::Survived, 3),
            (Verdict::TimedOut, 2),
            (Verdict::Error, 1),
            (Verdict::NotCovered, 4),
        ]);

        assert_eq!(counts.killed_by_tests, 7);
        assert_eq!(counts.not_covered, 4);
        assert_eq!(Metrics::new(counts), Metrics { mutation_coverage: 65.0, test_strength: 81.25 });
    }

    #[test]
    fn metrics_do_not_count_unstable_mutants_as_detected() {
        let counts = counts(&[(Verdict::KilledByTests, 2), (Verdict::Unstable, 1), (Verdict::NotCovered, 1)]);

        assert_eq!(counts.unstable, 1);
        assert_eq!(Metrics::new(counts), Metrics { mutation_coverage: 50.0, test_strength: 66.67 });
    }

    #[test]
    fn metrics_are_zero_without_mutants() {
        let zero = Metrics { mutation_coverage: 0.0, test_strength: 0.0 };
        assert_eq!(Metrics::new(VerdictCounts::default()), zero);
        assert_eq!(Metrics::new(counts(&[(Verdict::NotCovered, 3)])), zero);
    }

    #[test]
    fn thresholds_fail_below_the_score() {
        let counts = counts(&[(Verdict::KilledByTests, 3), (Verdict::Survived, 1), (Verdict::NotCovered, 1)]);

        assert_eq!(check(60.0, counts), None);
        assert_eq!(check(0.0, counts), None);
        assert_eq!(
            check(60.01, counts).as_deref(),
            Some("The mutation coverage is 60%, but `min-mutation-coverage` requires at least 60.01%.")
        );
    }

    #[test]
    fn thresholds_compare_with_the_printed_scores() {
        let counts = counts(&[(Verdict::KilledByTests, 2), (Verdict::Survived, 1)]);

        assert_eq!(check(66.67, counts), None);
        assert!(check(66.671, counts).is_some());
    }

    #[test]
    fn thresholds_are_percentages() {
        for threshold in [-1.0, 100.5, f64::NAN, f64::INFINITY] {
            let error = Thresholds::new(Some(threshold)).unwrap_err().to_string();
            assert!(error.contains("`min-mutation-coverage` must be a percentage from 0 to 100."), "{error}");
        }

        assert!(Thresholds::new(Some(0.0)).unwrap().is_empty());
        assert!(!Thresholds::new(Some(100.0)).unwrap().is_empty());
    }
}
