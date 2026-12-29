use std::path::PathBuf;
use std::time::Duration;

use serde::Deserialize;
use serde::Deserializer;

use crate::instrumentation::ProbeId;

/// The position of a test in the first run.
pub type TestIndex = u32;

/// The outcome of a test.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TestStatus {
    Passed,
    Failed,
    Errored,
    Skipped,
    Incomplete,
    Unknown,
}

/// A test of the project, in the order of the first run.
#[derive(Debug, Clone, Eq, PartialEq, Deserialize)]
pub struct Test {
    /// The identifier that PHPUnit gives to the test: `Class::method`, with `#` and the name of the data set if there is
    /// one, or the path of a PHPT file.
    pub id: String,
    /// The file of the class of the test, or the PHPT file.
    pub file: PathBuf,
    /// The class of the test, or `None` for a PHPT file.
    pub class: Option<String>,
    /// The method of the test, or `None` for a PHPT file.
    pub method: Option<String>,
    /// The tests that must run before the test: the class, and the method or `None` for every test of the class.
    pub depends: Vec<(String, Option<String>)>,
    /// The time of the test, with its `setUp()` and `tearDown()` methods.
    #[serde(deserialize_with = "deserialize_nanoseconds")]
    pub duration: Duration,
    /// The CPU time of the test, with the child processes that it has waited for.
    #[serde(deserialize_with = "deserialize_nanoseconds")]
    pub cpu_time: Duration,
    pub status: TestStatus,
    /// Whether the test leaves a file in the directory for temporary files. The next tests of its class can need the file.
    pub leaves_files: bool,
}

/// The tests that reach a probe.
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct Reach {
    /// The tests that execute the code of the probe, from the fastest to the slowest.
    pub tests: Vec<TestIndex>,
    /// Whether the code is executed outside the tests, such as in the bootstrap file or in a data provider.
    pub outside_tests: bool,
    /// Whether the code is executed before PHPUnit creates the tests, such as in the bootstrap file.
    pub while_loading: bool,
}

/// The tests that can detect a mutant.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum MutantReach<'run> {
    /// PHP executes the mutant when it loads the file, so every test can detect it.
    OnLoad,
    /// PHP loads the file of the mutant in a way that the file wrapper does not see, so the tests are not known.
    Unknown,
    /// The tests that execute the code of the mutant can detect it.
    Function(&'run Reach),
}

impl Reach {
    #[inline]
    #[must_use]
    pub const fn is_covered(&self) -> bool {
        self.outside_tests || !self.tests.is_empty()
    }
}

impl MutantReach<'_> {
    #[inline]
    #[must_use]
    pub const fn is_covered(self) -> bool {
        match self {
            Self::OnLoad | Self::Unknown => true,
            Self::Function(reach) => reach.is_covered(),
        }
    }
}

/// Creates the reach of each probe, from the first one to the last one.
pub(crate) fn create_reaches(
    tests: &[Test],
    probes: ProbeId,
    tests_by_probe: impl IntoIterator<Item = (ProbeId, Vec<TestIndex>)>,
    outside: &[ProbeId],
    loading: &[ProbeId],
) -> Vec<Reach> {
    let mut reaches = vec![Reach::default(); probes as usize];

    for (probe, mut tests_of_probe) in tests_by_probe {
        if let Some(reach) = reaches.get_mut(probe as usize) {
            tests_of_probe.retain(|&test| (test as usize) < tests.len());
            tests_of_probe.sort_by_key(|&test| (tests[test as usize].duration, test));

            reach.tests = tests_of_probe;
        }
    }

    for &probe in outside {
        if let Some(reach) = reaches.get_mut(probe as usize) {
            reach.outside_tests = true;
        }
    }

    for &probe in loading {
        if let Some(reach) = reaches.get_mut(probe as usize) {
            reach.while_loading = true;
        }
    }

    reaches
}

pub(crate) fn deserialize_nanoseconds<'de, D>(deserializer: D) -> Result<Duration, D::Error>
where
    D: Deserializer<'de>,
{
    u64::deserialize(deserializer).map(Duration::from_nanos)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::time::Duration;

    use pretty_assertions::assert_eq;

    use crate::reach::MutantReach;
    use crate::reach::Reach;
    use crate::reach::Test;
    use crate::reach::TestStatus;
    use crate::reach::create_reaches;

    fn parse_tests() -> Vec<Test> {
        serde_json::from_str(
            r#"[
                {"id": "T::a", "file": "/T.php", "class": "T", "method": "a", "depends": [], "duration": 3000, "cpu_time": 3000, "status": "passed", "leaves_files": false},
                {"id": "T::b#0", "file": "/T.php", "class": "T", "method": "b", "depends": [], "duration": 1000, "cpu_time": 2000, "status": "skipped", "leaves_files": false},
                {"id": "/c.phpt", "file": "/c.phpt", "class": null, "method": null, "depends": [], "duration": 1000, "cpu_time": 1000, "status": "unknown", "leaves_files": false}
            ]"#,
        )
        .unwrap()
    }

    #[test]
    fn tests_come_from_the_report() {
        let tests = parse_tests();

        assert_eq!(tests[1].id, "T::b#0");
        assert_eq!(tests[1].duration, Duration::from_micros(1));
        assert_eq!(tests[1].cpu_time, Duration::from_micros(2));
        assert_eq!(tests[1].status, TestStatus::Skipped);
        assert_eq!(tests[2].class, None);
    }

    #[test]
    fn reaches_list_the_fastest_tests_first() {
        let reaches =
            create_reaches(&parse_tests(), 4, [(1, vec![0, 1, 2]), (3, vec![0]), (9, vec![0])], &[0, 1], &[1]);

        assert_eq!(
            reaches,
            [
                Reach { tests: vec![], outside_tests: true, while_loading: false },
                Reach { tests: vec![1, 2, 0], outside_tests: true, while_loading: true },
                Reach::default(),
                Reach { tests: vec![0], outside_tests: false, while_loading: false },
            ]
        );
    }

    #[test]
    fn mutants_without_tests_are_not_covered() {
        assert!(MutantReach::OnLoad.is_covered());
        assert!(!MutantReach::Function(&Reach::default()).is_covered());
        assert!(
            MutantReach::Function(&Reach { tests: vec![], outside_tests: true, while_loading: false }).is_covered()
        );
        assert!(
            MutantReach::Function(&Reach { tests: vec![0], outside_tests: false, while_loading: false }).is_covered()
        );
    }
}
