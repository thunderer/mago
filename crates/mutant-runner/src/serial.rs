use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;

use crate::first_run::FirstRun;
use crate::selection::Selector;

/// The reason why the tests of a file do not run at the same time as other tests with such a reason.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub enum SerialReason {
    /// The tests change the entries of a directory of the project.
    WritesFiles { directory: PathBuf },
    /// The test fails when another process runs it at the same time.
    FailsInParallel { test: String },
    /// PHP stopped before the parallel check of the file ended.
    NotChecked,
    /// The tests need the result of a test that is not safe in parallel.
    Depends,
}

/// The test files that are not safe in parallel, with the reason for each of them.
pub type SerialFiles = BTreeMap<PathBuf, SerialReason>;

/// Finds the test files that are not safe in parallel, without running a test.
pub(crate) fn find_serial_files(first_run: &FirstRun) -> SerialFiles {
    let mut files = SerialFiles::new();
    for (directory, writers) in &first_run.writers {
        for file in writers {
            files.entry(file.clone()).or_insert_with(|| SerialReason::WritesFiles { directory: directory.clone() });
        }
    }

    files
}

/// Adds the files of the tests that need the result of a test that is not safe in parallel.
pub(crate) fn add_dependents(first_run: &FirstRun, files: &mut SerialFiles) {
    let known_files: Vec<PathBuf> = files.keys().cloned().collect();
    let selector = Selector::new(&first_run.tests).with_serial_files(known_files.iter().map(PathBuf::as_path));
    for file in selector.get_serial_files() {
        files.entry(file.to_path_buf()).or_insert(SerialReason::Depends);
    }
}

/// Splits test files into groups with a similar total time. Each group keeps the order of its files.
pub(crate) fn split_files<'run>(files: &[(&'run Path, u128)], groups: usize) -> Vec<Vec<&'run Path>> {
    let mut order: Vec<usize> = (0..files.len()).collect();
    order.sort_by_key(|&index| std::cmp::Reverse(files[index].1));

    let mut positions: Vec<(u128, Vec<usize>)> = vec![(0, Vec::new()); groups.clamp(1, files.len().max(1))];
    for index in order {
        if let Some((time, group)) = positions.iter_mut().min_by_key(|(time, group)| (*time, group.len())) {
            *time += files[index].1;
            group.push(index);
        }
    }

    positions
        .into_iter()
        .filter(|(_, group)| !group.is_empty())
        .map(|(_, mut group)| {
            group.sort_unstable();

            group.into_iter().map(|index| files[index].0).collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::collections::BTreeSet;
    use std::path::Path;
    use std::path::PathBuf;
    use std::time::Duration;

    use pretty_assertions::assert_eq;

    use crate::discovery::Discovery;
    use crate::first_run::FirstRun;
    use crate::memory::MemoryUse;
    use crate::reach::Test;
    use crate::reach::TestStatus;
    use crate::serial::SerialReason;
    use crate::serial::find_serial_files;
    use crate::serial::split_files;

    #[test]
    fn serial_check_splits_the_files_by_time() {
        let [a, b, c, d] = ["a", "b", "c", "d"].map(Path::new);
        let files = [(a, 3), (b, 9), (c, 4), (d, 3)];

        assert_eq!(split_files(&files, 2), [vec![b], vec![a, c, d]]);
        assert_eq!(split_files(&files, 0), [vec![a, b, c, d]]);
        assert_eq!(split_files(&files[..1], 4), [vec![a]]);
        assert_eq!(split_files(&[], 4), Vec::<Vec<&Path>>::new());
    }

    #[test]
    fn test_files_that_change_a_directory_are_not_safe_in_parallel() {
        let test = |file: &str| Test {
            id: format!("{file}::a"),
            file: PathBuf::from(file),
            class: Some(file.to_string()),
            method: Some("a".to_string()),
            depends: Vec::new(),
            duration: Duration::ZERO,
            cpu_time: Duration::ZERO,
            status: TestStatus::Passed,
            leaves_files: false,
        };
        let first_run = FirstRun {
            discovery: Discovery {
                phpunit_version: "13.1.14".to_string(),
                configuration: PathBuf::from("phpunit.xml"),
                bootstrap: None,
                test_paths: Vec::new(),
            },
            duration: Duration::ZERO,
            tests: vec![test("a"), test("b"), test("d")],
            longest_pause: Duration::ZERO,
            loading_cpu_time: Duration::ZERO,
            pause_cpu_time: Duration::ZERO,
            memory: MemoryUse::default(),
            reaches: Vec::new(),
            probes: Vec::new(),
            missed: Vec::new(),
            writers: BTreeMap::from([(
                PathBuf::from("cache"),
                BTreeSet::from([PathBuf::from("b"), PathBuf::from("d")]),
            )]),
        };
        let writes_files = SerialReason::WritesFiles { directory: PathBuf::from("cache") };

        assert_eq!(
            find_serial_files(&first_run),
            BTreeMap::from([(PathBuf::from("b"), writes_files.clone()), (PathBuf::from("d"), writes_files)])
        );
    }
}
