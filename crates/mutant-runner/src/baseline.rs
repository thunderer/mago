use std::collections::HashSet;
use std::hash::BuildHasher;
use std::hash::RandomState;

use crate::reach::TestIndex;

/// The results of tests with the original code, when only some tests run.
///
/// The result of a test can depend on the tests before it, so each result belongs to a list of tests that run in order.
#[derive(Debug, Default)]
pub(crate) struct Baseline {
    hasher: RandomState,
    passed: HashSet<u64>,
    failed: HashSet<u64>,
}

impl Baseline {
    /// Adds a list of tests that all pass.
    pub(crate) fn add_passed(&mut self, tests: &[TestIndex]) {
        let mut hash = 0;
        for &test in tests {
            hash = self.hasher.hash_one((hash, test));
            self.passed.insert(hash);
        }
    }

    /// Adds a list of tests whose last test does not pass.
    pub(crate) fn add_failed(&mut self, tests: &[TestIndex]) {
        let hash = self.get_hash(tests);
        self.failed.insert(hash);
    }

    /// Checks if the last of the given tests is known to pass after the other ones.
    pub(crate) fn has_passed(&self, tests: &[TestIndex]) -> bool {
        self.passed.contains(&self.get_hash(tests))
    }

    /// Checks if the last of the given tests is known to fail after the other ones.
    pub(crate) fn has_failed(&self, tests: &[TestIndex]) -> bool {
        self.failed.contains(&self.get_hash(tests))
    }

    fn get_hash(&self, tests: &[TestIndex]) -> u64 {
        tests.iter().fold(0, |hash, test| self.hasher.hash_one((hash, *test)))
    }
}

#[cfg(test)]
mod tests {
    use crate::baseline::Baseline;

    #[test]
    fn result_belongs_to_the_tests_that_ran_before() {
        let mut baseline = Baseline::default();
        baseline.add_passed(&[1, 2, 3]);
        baseline.add_failed(&[2, 3]);

        assert!(baseline.has_passed(&[1]) && baseline.has_passed(&[1, 2]) && baseline.has_passed(&[1, 2, 3]));
        assert!(!baseline.has_passed(&[2]) && !baseline.has_passed(&[1, 3]) && !baseline.has_passed(&[1, 2, 3, 4]));
        assert!(baseline.has_failed(&[2, 3]) && !baseline.has_failed(&[2]) && !baseline.has_failed(&[1, 2, 3]));
    }
}
