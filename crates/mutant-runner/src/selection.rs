use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use crate::reach::MutantReach;
use crate::reach::Test;
use crate::reach::TestIndex;

/// The largest compiled regular expression of PHP, in code units: PCRE2 keeps an offset in the compiled code in two
/// bytes.
const MAXIMUM_COMPILED_SIZE: usize = 0xFFFF;
const MINIMUM_TEST_TIME: Duration = Duration::from_micros(500);
/// The share of the time of a selection that its fast check can take.
const FAST_CHECK_SHARE: u32 = 100;
/// The shortest time of a selection with a fast check, as a multiple of the time to start PHPUnit.
const FAST_CHECK_MINIMUM: u32 = 64;

/// The tests to run against a mutant.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Selection<'run> {
    /// The files of the tests, in the order in which they run.
    pub files: Vec<&'run Path>,
    /// The regular expression that selects the tests in the files, or `None` to run all of them.
    pub filter: Option<String>,
    /// The tests that run if the mutant survives, in the order in which they run.
    pub tests: Vec<TestIndex>,
    /// The time of these tests in the first run.
    pub time: Duration,
    /// Whether the selection has every test of the project, of the kind that `is_serial` tells.
    pub runs_all: bool,
    /// Whether the tests are not safe when other tests of this kind run at the same time.
    pub is_serial: bool,
}

/// Selects the tests to run against the mutants.
#[derive(Debug)]
pub struct Selector<'run> {
    tests: &'run [Test],
    methods: HashMap<(&'run str, &'run str), Vec<TestIndex>>,
    classes: HashMap<&'run str, Vec<TestIndex>>,
    files: HashMap<&'run Path, Vec<TestIndex>>,
    dependencies: HashMap<TestIndex, Vec<TestIndex>>,
    dependents: HashMap<TestIndex, Vec<TestIndex>>,
    serial_files: BTreeSet<&'run Path>,
    /// The number of mutants that each test reaches. It is empty if there is no fast check.
    reached_mutants: Vec<u32>,
    /// The longest filter that the command line of a test run has room for.
    filter_room: usize,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Precision {
    DataSet,
    Method,
}

impl<'run> Selector<'run> {
    #[must_use]
    pub fn new(tests: &'run [Test]) -> Self {
        let mut selector = Self {
            tests,
            methods: HashMap::new(),
            classes: HashMap::new(),
            files: HashMap::new(),
            dependencies: HashMap::new(),
            dependents: HashMap::new(),
            serial_files: BTreeSet::new(),
            reached_mutants: Vec::new(),
            filter_room: usize::MAX,
        };

        for (index, test) in (0..).zip(tests) {
            selector.files.entry(&test.file).or_default().push(index);
            if let (Some(class), Some(method)) = (&test.class, &test.method) {
                selector.methods.entry((class, method)).or_default().push(index);
                selector.classes.entry(class).or_default().push(index);
            }
        }

        for (index, test) in (0..).zip(tests) {
            if test.leaves_files
                && let Some(class) = &test.class
            {
                let next = selector.classes[class.as_str()].iter().copied().filter(|&next| next > index);

                selector.dependents.entry(index).or_default().extend(next);
            }

            for (class, method) in &test.depends {
                let dependencies = match method {
                    Some(method) => selector.methods.get(&(class.as_str(), method.as_str())),
                    None => selector.classes.get(class.as_str()),
                };

                for &dependency in dependencies.into_iter().flatten() {
                    selector.dependencies.entry(index).or_default().push(dependency);
                    selector.dependents.entry(dependency).or_default().push(index);
                }
            }
        }

        selector
    }

    /// Sets the longest filter that the command line of a test run has room for, as [`get_argument_length`] counts it.
    #[must_use]
    pub fn with_filter_room(mut self, room: usize) -> Self {
        self.filter_room = room;
        self
    }

    /// Marks the tests of the given files as not safe in parallel, and the tests that need their results.
    #[must_use]
    pub fn with_serial_files(mut self, files: impl IntoIterator<Item = &'run Path>) -> Self {
        let mut stack: Vec<&'run Path> = files.into_iter().collect();
        while let Some(file) = stack.pop() {
            if self.serial_files.insert(file) {
                let dependents =
                    self.files.get(file).into_iter().flatten().filter_map(|test| self.dependents.get(test));

                stack.extend(dependents.flatten().map(|&test| &*self.tests[test as usize].file));
            }
        }

        self
    }

    /// Sets the number of mutants that each test reaches, to choose the tests of the fast checks.
    #[must_use]
    pub(crate) fn with_reached_mutants(mut self, reached_mutants: Vec<u32>) -> Self {
        self.reached_mutants = reached_mutants;

        self
    }

    /// Returns the identifier that PHPUnit gives to a test.
    pub(crate) fn get_id(&self, test: TestIndex) -> &'run str {
        &self.tests[test as usize].id
    }

    /// Returns the file of a test.
    pub(crate) fn get_file(&self, id: &str) -> Option<&'run Path> {
        self.tests.iter().find(|test| test.id == id).map(|test| &*test.file)
    }

    /// Returns the files of the tests that are not safe in parallel.
    #[must_use]
    pub fn get_serial_files(&self) -> &BTreeSet<&'run Path> {
        &self.serial_files
    }

    /// Selects the tests that can detect a mutant, in several steps. A step runs if the previous one passes.
    ///
    /// All tests run if the tests that reach the mutant are not known, or if the mutant is also reached outside the tests.
    /// The first step is then the known tests: the ones that reach the mutant, or `neighbors`, which reach other code in
    /// its file. The next step has only the tests that did not run. The tests always run in the order of the first run,
    /// because a test can depend on the ones before it.
    ///
    /// The tests that are not safe in parallel have their own step, after the other tests.
    #[must_use]
    pub fn select(&self, reach: MutantReach<'_>, neighbors: &[TestIndex]) -> Vec<Selection<'run>> {
        let (tests, runs_all) = match reach {
            MutantReach::OnLoad | MutantReach::Unknown => (neighbors, true),
            MutantReach::Function(reach) => (&*reach.tests, reach.outside_tests),
        };

        let mut selections = self.select_known(tests);
        if runs_all {
            let known: BTreeSet<TestIndex> =
                selections.iter().flat_map(|selection| &selection.tests).copied().collect();

            selections.extend([false, true].into_iter().filter_map(|is_serial| self.select_rest(&known, is_serial)));
        }

        selections
    }

    /// Selects the tests of a selection until the given one, or all of them if this test is not in the selection.
    #[must_use]
    pub fn select_until(&self, selection: &Selection<'run>, id: &str) -> Selection<'run> {
        match selection.tests.iter().position(|&test| self.tests[test as usize].id == id) {
            Some(position) if position + 1 < selection.tests.len() => {
                self.create_selection(selection.tests[..=position].to_vec(), selection.is_serial)
            }
            _ => selection.clone(),
        }
    }

    /// Selects a test of a selection, and the tests that must run before it.
    #[must_use]
    pub fn select_alone(&self, selection: &Selection<'run>, id: &str) -> Option<Selection<'run>> {
        let test = selection.tests.iter().copied().find(|&test| self.tests[test as usize].id == id)?;

        Some(self.create_selection(follow(&[test], &self.dependencies), selection.is_serial))
    }

    /// Selects the tests of a long selection that probably detect a mutant after a short time: a test that is fast and that
    /// reaches few mutants comes first. If they pass, the whole selection must still run.
    ///
    /// The result keeps the time and the limit of the whole selection, so that it has the same time limit. It is `None` if
    /// the selection is short.
    #[must_use]
    pub(crate) fn select_fast_check(&self, selection: &Selection<'run>, startup: Duration) -> Option<Selection<'run>> {
        if self.reached_mutants.is_empty()
            || selection.runs_all
            || selection.is_serial
            || selection.time < startup * FAST_CHECK_MINIMUM
        {
            return None;
        }

        let get_time = |test: TestIndex| self.tests[test as usize].duration + MINIMUM_TEST_TIME;
        let mut candidates = selection.tests.clone();
        candidates.sort_by_key(|&test| {
            let mutants = u128::from(self.reached_mutants[test as usize].max(1));

            (get_time(test).as_micros().next_power_of_two() * mutants, test)
        });

        let mut rest = selection.time / FAST_CHECK_SHARE;
        candidates.retain(|&test| match rest.checked_sub(get_time(test)) {
            Some(time) => {
                rest = time;

                true
            }
            None => false,
        });

        (!candidates.is_empty()).then(|| Selection {
            time: selection.time,
            ..self.create_selection(follow(&candidates, &self.dependencies), false)
        })
    }

    fn is_serial(&self, file: &Path) -> bool {
        self.serial_files.contains(file)
    }

    /// Selects the given tests, and the tests that are connected to them by dependencies: at first the ones that are safe
    /// in parallel, and then the other ones.
    fn select_known(&self, tests: &[TestIndex]) -> Vec<Selection<'run>> {
        let (serial, parallel): (Vec<TestIndex>, Vec<TestIndex>) =
            self.add_dependencies(tests).into_iter().partition(|&test| self.is_serial(&self.tests[test as usize].file));

        [(parallel, false), (serial, true)]
            .into_iter()
            .filter(|(tests, _)| !tests.is_empty())
            .map(|(tests, is_serial)| self.create_selection(follow(&tests, &self.dependencies), is_serial))
            .collect()
    }

    /// Selects the tests that are not known, and the tests that must run before them.
    fn select_rest(&self, known: &BTreeSet<TestIndex>, is_serial: bool) -> Option<Selection<'run>> {
        let rest: Vec<TestIndex> = (0..)
            .zip(self.tests)
            .filter(|(index, test)| !known.contains(index) && self.is_serial(&test.file) == is_serial)
            .map(|(index, _)| index)
            .collect();
        let rest: BTreeSet<TestIndex> = follow(&rest, &self.dependencies).into_iter().collect();
        let files = self.sort_files(rest.iter().map(|&test| &*self.tests[test as usize].file));
        if files.is_empty() {
            return None;
        }

        let selection = Selection { runs_all: true, ..self.create_unfiltered(files, is_serial) };
        let Some((filter, tests)) = self.create_exclusion(&selection.tests, &rest) else {
            return Some(selection);
        };

        Some(Selection { filter: Some(filter), time: self.get_time(&tests), tests, ..selection })
    }

    fn create_selection(&self, tests: Vec<TestIndex>, is_serial: bool) -> Selection<'run> {
        let files = self.sort_files(tests.iter().map(|&test| &*self.tests[test as usize].file));
        let filter = [Precision::DataSet, Precision::Method]
            .into_iter()
            .find_map(|precision| self.create_filter(&tests, precision).map(|filter| (precision, filter)));

        let Some((precision, filter)) = filter else {
            return self.create_unfiltered(files, is_serial);
        };

        let tests = match precision {
            Precision::DataSet => tests,
            Precision::Method => self.add_data_sets(&tests),
        };

        Selection { files, filter: Some(filter), time: self.get_time(&tests), tests, runs_all: false, is_serial }
    }

    /// Selects every test in the files of a selection.
    #[must_use]
    pub fn without_filter(&self, selection: Selection<'run>) -> Selection<'run> {
        Selection { runs_all: selection.runs_all, ..self.create_unfiltered(selection.files, selection.is_serial) }
    }

    /// Selects every test in the test files of the given selections, or in all test files with `runs_all`: at first the
    /// files that are safe in parallel, and then the other ones.
    ///
    /// A file is left out if one of the selections has all its tests, because that selection runs the whole file.
    #[must_use]
    pub fn select_whole_files(&self, selections: &[Selection<'run>], runs_all: bool) -> Vec<Selection<'run>> {
        let mut files: BTreeSet<&'run Path> = if runs_all {
            self.files.keys().copied().collect()
        } else {
            selections.iter().flat_map(|selection| selection.files.iter().copied()).collect()
        };

        for selection in selections {
            let mut counts: HashMap<&Path, usize> = HashMap::new();
            for &test in &selection.tests {
                *counts.entry(&*self.tests[test as usize].file).or_default() += 1;
            }

            files.retain(|file| counts.get(file) != self.files.get(file).map(Vec::len).as_ref());
        }

        [false, true]
            .into_iter()
            .filter_map(|is_serial| {
                let files = self.sort_files(files.iter().copied().filter(|file| self.is_serial(file) == is_serial));
                let all = self.files.keys().filter(|file| self.is_serial(file) == is_serial).count();
                let runs_all = runs_all && files.len() == all;

                (!files.is_empty()).then(|| Selection { runs_all, ..self.create_unfiltered(files, is_serial) })
            })
            .collect()
    }

    /// Selects every test in the given files.
    pub(crate) fn create_unfiltered(&self, files: Vec<&'run Path>, is_serial: bool) -> Selection<'run> {
        let tests: Vec<TestIndex> = files.iter().filter_map(|file| self.files.get(file)).flatten().copied().collect();

        Selection { files, filter: None, time: self.get_time(&tests), tests, runs_all: false, is_serial }
    }

    fn get_time(&self, tests: &[TestIndex]) -> Duration {
        tests.iter().map(|&test| self.tests[test as usize].duration).sum()
    }

    /// Returns the files in the order of the first run.
    fn sort_files(&self, files: impl IntoIterator<Item = &'run Path>) -> Vec<&'run Path> {
        let files: BTreeSet<(TestIndex, &'run Path)> =
            files.into_iter().filter_map(|file| Some((*self.files.get(file)?.first()?, file))).collect();

        files.into_iter().map(|(_, file)| file).collect()
    }

    /// Follows the dependencies between the tests: first to the tests that receive the results of the given ones, and
    /// then to the tests that must run before any of these.
    fn add_dependencies(&self, tests: &[TestIndex]) -> Vec<TestIndex> {
        let dependents = follow(tests, &self.dependents);

        follow(&dependents, &self.dependencies)
    }

    fn add_data_sets(&self, tests: &[TestIndex]) -> Vec<TestIndex> {
        let methods: BTreeSet<_> = tests.iter().filter_map(|&test| get_method(&self.tests[test as usize])).collect();

        let mut tests: Vec<TestIndex> =
            methods.iter().filter_map(|method| self.methods.get(method)).flatten().copied().collect();
        tests.sort_unstable();

        tests
    }

    /// Creates a regular expression that leaves out the tests that are not in `rest`, and returns it with the tests that run.
    ///
    /// Returns `None` if every test must run, if the expression is too large, or if a test is a PHPT file.
    fn create_exclusion(&self, tests: &[TestIndex], rest: &BTreeSet<TestIndex>) -> Option<(String, Vec<TestIndex>)> {
        if tests.iter().any(|&test| get_method(&self.tests[test as usize]).is_none()) {
            return None;
        }

        let (tests, left_out): (Vec<TestIndex>, Vec<TestIndex>) = tests.iter().partition(|test| rest.contains(test));
        if left_out.is_empty() {
            return None;
        }

        let filter = format!("/^(?!(?:{})\\z)/s", self.create_names(&left_out, Precision::DataSet)?);

        self.accepts(&filter).then_some((filter, tests))
    }

    /// Creates a regular expression that selects the tests.
    ///
    /// Returns `None` if the expression is too large, or if a test is a PHPT file, because PHPUnit cannot select those.
    fn create_filter(&self, tests: &[TestIndex], precision: Precision) -> Option<String> {
        let filter = format!("/^(?:{})\\z/s", self.create_names(tests, precision)?);

        self.accepts(&filter).then_some(filter)
    }

    /// Determines whether PHP can compile the filter, and whether the command line has room for it.
    ///
    /// A character takes at most two code units in the compiled expression, and the start of an alternative or the
    /// end of a group takes three.
    fn accepts(&self, filter: &str) -> bool {
        let branches = filter.bytes().filter(|byte| matches!(byte, b'|' | b')')).count();

        2 * filter.len() + branches <= MAXIMUM_COMPILED_SIZE && get_argument_length(filter) <= self.filter_room
    }

    /// Creates a regular expression for the names that PHPUnit gives to the tests: `Class::method`, with
    /// ` with data set #0` or ` with data set "name"` if there is a data set.
    ///
    /// Returns `None` if a test is a PHPT file.
    fn create_names(&self, tests: &[TestIndex], precision: Precision) -> Option<String> {
        let mut classes: BTreeMap<&str, BTreeMap<&str, Vec<TestIndex>>> = BTreeMap::new();
        for &test in tests {
            let (class, method) = get_method(&self.tests[test as usize])?;

            classes.entry(class).or_default().entry(method).or_default().push(test);
        }

        let classes: Vec<String> = classes
            .into_iter()
            .map(|(class, methods)| {
                let methods: Vec<String> = methods
                    .into_iter()
                    .map(|(method, tests)| self.create_method_filter(class, method, &tests, precision))
                    .collect();

                format!("{}::(?:{})", quote(class), methods.join("|"))
            })
            .collect();

        Some(classes.join("|"))
    }

    fn create_method_filter(&self, class: &str, method: &str, tests: &[TestIndex], precision: Precision) -> String {
        let name = quote(method);
        if precision == Precision::Method || self.methods[&(class, method)].len() == tests.len() {
            return format!("{name}(?: with data set .+)?");
        }

        let data_sets: Vec<String> = tests
            .iter()
            .map(|&test| {
                let id = &self.tests[test as usize].id;
                let data_set = id.get(class.len() + "::".len() + method.len() + "#".len()..).unwrap_or_default();

                if data_set.parse::<i64>().is_ok() {
                    format!("#{}", quote(data_set))
                } else {
                    format!("\"{}\"", quote(data_set))
                }
            })
            .collect();

        format!("{name} with data set (?:{})", data_sets.join("|"))
    }
}

/// Returns the most characters that an argument takes in a command line on Windows: the quotes around it, and a `\`
/// before each `"` and each `\`.
#[must_use]
pub fn get_argument_length(argument: &str) -> usize {
    argument.len() + argument.bytes().filter(|byte| matches!(byte, b'"' | b'\\')).count() + 2
}

fn follow(tests: &[TestIndex], relations: &HashMap<TestIndex, Vec<TestIndex>>) -> Vec<TestIndex> {
    let mut selected: BTreeSet<TestIndex> = tests.iter().copied().collect();
    let mut stack = tests.to_vec();
    while let Some(test) = stack.pop() {
        stack.extend(relations.get(&test).into_iter().flatten().copied().filter(|&test| selected.insert(test)));
    }

    selected.into_iter().collect()
}

fn get_method(test: &Test) -> Option<(&str, &str)> {
    Some((test.class.as_deref()?, test.method.as_deref()?))
}

/// Escapes a text for a regular expression. Characters that PHP or a command line cannot transfer match any text.
fn quote(text: &str) -> String {
    let mut quoted = String::with_capacity(text.len());
    for character in text.chars() {
        if character.is_ascii_control() || character == char::REPLACEMENT_CHARACTER {
            quoted.push_str(".+");
        } else {
            if character.is_ascii_punctuation() && character != '_' {
                quoted.push('\\');
            }

            quoted.push(character);
        }
    }

    quoted
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::path::Path;
    use std::path::PathBuf;
    use std::time::Duration;

    use pretty_assertions::assert_eq;

    use crate::reach::MutantReach;
    use crate::reach::Reach;
    use crate::reach::Test;
    use crate::reach::TestIndex;
    use crate::reach::TestStatus;
    use crate::selection::Selection;
    use crate::selection::Selector;

    fn test(class: &str, method: &str, data_set: Option<&str>, milliseconds: u64) -> Test {
        let data_set = data_set.map(|name| format!("#{name}")).unwrap_or_default();

        Test {
            id: format!("{class}::{method}{data_set}"),
            file: PathBuf::from(format!("/tests/{}.php", class.replace('\\', "/"))),
            class: Some(class.to_string()),
            method: Some(method.to_string()),
            depends: Vec::new(),
            duration: Duration::from_millis(milliseconds),
            cpu_time: Duration::from_millis(milliseconds),
            status: TestStatus::Passed,
            leaves_files: false,
        }
    }

    fn phpt() -> Test {
        Test {
            id: "/tests/x.phpt".to_string(),
            file: PathBuf::from("/tests/x.phpt"),
            class: None,
            method: None,
            depends: Vec::new(),
            duration: Duration::from_millis(7),
            cpu_time: Duration::from_millis(7),
            status: TestStatus::Passed,
            leaves_files: false,
        }
    }

    fn select(tests: &[Test], reached: &[TestIndex]) -> (Vec<PathBuf>, Option<String>, usize, u128) {
        let reach = Reach { tests: reached.to_vec(), outside_tests: false, while_loading: false };
        let selector = Selector::new(tests);
        let mut selections = selector.select(MutantReach::Function(&reach), &[]);
        assert_eq!(selections.len(), 1);
        let Selection { files, filter, tests, time, .. } = selections.remove(0);

        (files.into_iter().map(Path::to_path_buf).collect(), filter, tests.len(), time.as_millis())
    }

    #[test]
    fn selection_keeps_the_order_of_the_first_run() {
        let tests = [test("A\\Slow", "a", None, 9), test("Fast", "a", None, 3), test("Fast", "b", None, 4), phpt()];

        assert_eq!(
            select(&tests, &[1, 2, 0]),
            (
                vec![PathBuf::from("/tests/A/Slow.php"), PathBuf::from("/tests/Fast.php")],
                Some(r"/^(?:A\\Slow::(?:a(?: with data set .+)?)|Fast::(?:a(?: with data set .+)?|b(?: with data set .+)?))\z/s".to_string()),
                3,
                16,
            )
        );
    }

    #[test]
    fn selection_names_the_data_sets_when_only_some_reach_the_mutant() {
        let tests = [
            test("T", "a", Some("0"), 1),
            test("T", "a", Some("a/b \"c\" #1\n\u{fffd}ż_"), 2),
            test("T", "a", Some("-1"), 3),
            test("T", "a", Some("unused"), 4),
        ];

        let (_, filter, count, time) = select(&tests, &[0, 1, 2]);
        assert_eq!(filter.unwrap(), r#"/^(?:T::(?:a with data set (?:#0|"a\/b \"c\" \#1.+.+ż_"|#\-1)))\z/s"#);
        assert_eq!((count, time), (3, 6));

        let (_, filter, count, time) = select(&tests, &[0, 1, 2, 3]);
        assert_eq!(filter.unwrap(), r"/^(?:T::(?:a(?: with data set .+)?))\z/s");
        assert_eq!((count, time), (4, 10));
    }

    #[test]
    fn selection_drops_the_data_sets_and_then_the_filter_when_it_is_too_long() {
        let mut tests: Vec<Test> = (0..5000).map(|index| test("T", "a", Some(&format!("set {index}")), 1)).collect();
        let reached: Vec<TestIndex> = (0..4999).collect();
        let (_, filter, count, _) = select(&tests, &reached);
        assert_eq!(filter.unwrap(), r"/^(?:T::(?:a(?: with data set .+)?))\z/s");
        assert_eq!(count, 5000);

        tests = (0..5000).map(|index| test("T", &format!("method{index}"), None, 1)).collect();
        let (files, filter, count, _) = select(&tests, &reached);
        assert_eq!((files.len(), filter, count), (1, None, 5000));
    }

    #[test]
    fn selection_runs_whole_files_with_phpt_tests() {
        let tests = [test("T", "a", None, 1), test("T", "b", None, 2), phpt(), test("U", "a", None, 1)];
        let (files, filter, count, time) = select(&tests, &[0, 2]);

        assert_eq!(files, [PathBuf::from("/tests/T.php"), PathBuf::from("/tests/x.phpt")]);
        assert_eq!((filter, count, time), (None, 3, 10));
    }

    #[test]
    fn selection_follows_the_dependencies_of_the_tests() {
        let mut tests: Vec<Test> = ["a", "b", "c", "d", "e"].map(|method| test("T", method, None, 1)).into();
        tests[1].depends = vec![("T".to_string(), Some("a".to_string())), ("T".to_string(), Some("d".to_string()))];
        tests[2].depends = vec![("T".to_string(), Some("b".to_string()))];

        assert_eq!(select(&tests, &[0]).2, 4);
        assert_eq!(select(&tests, &[2]).2, 4);
        assert_eq!(select(&tests, &[4]).2, 1);

        tests.push(test("U", "a", None, 1));
        tests[5].depends = vec![("T".to_string(), None)];
        assert_eq!(select(&tests, &[4]).2, 6);
    }

    #[test]
    fn selection_has_all_tests_for_a_mutant_outside_the_tests() {
        let tests =
            [test("A", "a", None, 1), test("B", "a", None, 2), test("C", "a", None, 3), test("C", "b", None, 4)];
        let selector = Selector::new(&tests);
        let reach = Reach { tests: vec![2], outside_tests: true, while_loading: false };
        let rest = |files: &[&'static str], filter: Option<&str>, tests: &[TestIndex], milliseconds| Selection {
            files: files.iter().map(|&file| Path::new(file)).collect(),
            filter: filter.map(str::to_string),
            tests: tests.to_vec(),
            time: Duration::from_millis(milliseconds),
            runs_all: true,
            is_serial: false,
        };
        let [a, b, c] = ["/tests/A.php", "/tests/B.php", "/tests/C.php"];

        let selections = selector.select(MutantReach::Function(&reach), &[]);
        assert_eq!(selections[0].tests, [2]);
        let filter = r"/^(?!(?:C::(?:a(?: with data set .+)?))\z)/s";
        assert_eq!(selections[1..], [rest(&[a, b, c], Some(filter), &[0, 1, 3], 7)]);

        let selections = selector.select(MutantReach::OnLoad, &[2, 3]);
        assert_eq!(selections[0].tests, [2, 3]);
        assert_eq!(selections[1..], [rest(&[a, b], None, &[0, 1], 3)]);

        assert_eq!(selector.select(MutantReach::OnLoad, &[]), [rest(&[a, b, c], None, &[0, 1, 2, 3], 10)]);
        assert_eq!(selector.select(MutantReach::Unknown, &[0, 1, 2, 3]).len(), 1);
    }

    #[test]
    fn selection_of_the_other_tests_leaves_out_only_the_known_ones() {
        let mut tests = vec![
            test("T", "a", Some("0"), 1),
            test("T", "a", Some("b/c"), 1),
            test("T", "b", None, 1),
            test("T", "c", None, 1),
        ];
        let get_rest = |tests: &[Test], known: &[TestIndex]| {
            let mut selections = Selector::new(tests).select(MutantReach::Unknown, known);
            let Selection { filter, tests, .. } = selections.remove(1);

            (filter, tests)
        };

        let filter = r#"/^(?!(?:T::(?:a with data set (?:"b\/c")|b(?: with data set .+)?))\z)/s"#;
        assert_eq!(get_rest(&tests, &[1, 2]), (Some(filter.to_string()), vec![0, 3]));

        tests[3].depends = vec![("T".to_string(), Some("b".to_string()))];
        tests.push(test("T", "d", None, 1));
        tests[4].depends = vec![("T".to_string(), Some("b".to_string()))];
        let filter = r"/^(?!(?:T::(?:c(?: with data set .+)?))\z)/s";
        assert_eq!(get_rest(&tests, &[3]), (Some(filter.to_string()), vec![0, 1, 2, 4]));

        let tests = [test("T", "a", None, 1), phpt(), test("U", "a", None, 1), test("U", "b", None, 1)];
        assert_eq!(get_rest(&tests, &[2]), (None, vec![0, 1, 2, 3]));
    }

    #[test]
    fn selection_without_filter_has_every_test_of_the_files() {
        let tests = [test("A", "a", None, 1), test("A", "b", None, 2), test("B", "a", None, 4)];
        let selector = Selector::new(&tests);
        let reach = Reach { tests: vec![0], outside_tests: false, while_loading: false };
        let selection = selector.without_filter(selector.select(MutantReach::Function(&reach), &[]).remove(0));

        assert_eq!((selection.filter, selection.tests, selection.time), (None, vec![0, 1], Duration::from_millis(3)));
    }

    #[test]
    fn whole_files_have_every_test_of_the_files_that_no_step_runs_as_a_whole() {
        let tests = [
            test("A", "a", None, 1),
            test("B", "a", None, 2),
            test("B", "b", None, 4),
            test("C", "a", None, 8),
            test("C", "b", None, 16),
            test("D", "a", None, 32),
        ];
        let selector = Selector::new(&tests).with_serial_files([Path::new("/tests/B.php")]);
        let select = |tests: &[TestIndex], runs_all| -> Vec<_> {
            let reach = Reach { tests: tests.to_vec(), outside_tests: false, while_loading: false };
            let steps = if tests.is_empty() { Vec::new() } else { selector.select(MutantReach::Function(&reach), &[]) };

            selector
                .select_whole_files(&steps, runs_all)
                .into_iter()
                .map(|selection| (selection.tests, selection.filter, selection.is_serial, selection.runs_all))
                .collect()
        };

        assert_eq!(select(&[2, 4], false), [(vec![3, 4], None, false, false), (vec![1, 2], None, true, false)]);
        assert_eq!(select(&[2, 3, 4], false), [(vec![1, 2], None, true, false)]);
        assert_eq!(select(&[3, 4], true), [(vec![0, 5], None, false, false), (vec![1, 2], None, true, true)]);
        assert_eq!(select(&[], true), [(vec![0, 3, 4, 5], None, false, true), (vec![1, 2], None, true, true)]);
        assert_eq!(select(&[], false), []);
    }

    #[test]
    fn fast_check_has_the_fast_tests_that_reach_few_mutants() {
        let mut tests = vec![
            test("Slow", "a", None, 1000),
            test("Broad", "a", None, 4),
            test("Narrow", "a", None, 4),
            test("Narrow", "b", None, 4),
            test("Slow", "b", None, 200),
        ];
        let reach = Reach { tests: vec![0, 1, 2, 3, 4], outside_tests: true, while_loading: false };
        let select = |tests: &[Test], startup| {
            let selector = Selector::new(tests).with_reached_mutants(vec![1, 50, 2, 3, 1]);
            let selections = selector.select(MutantReach::Function(&reach), &[]);
            let fast_check = selector.select_fast_check(&selections[0], Duration::from_millis(startup));

            fast_check.map(|selection| {
                assert_eq!(selection.time, selections[0].time);

                selection.tests
            })
        };

        assert_eq!(select(&tests, 18), Some(vec![2, 3]));
        assert_eq!(select(&tests, 19), None);

        tests[2].depends = vec![("Broad".to_string(), None)];
        assert_eq!(select(&tests, 0), Some(vec![1, 2, 3]));

        let selector = Selector::new(&tests);
        let selections = selector.select(MutantReach::Function(&reach), &[]);
        assert_eq!(selector.select_fast_check(&selections[0], Duration::ZERO), None);
    }

    #[test]
    fn selection_of_one_test_has_the_tests_that_it_needs() {
        let mut tests = ["a", "b", "c", "d"].map(|method| test("T", method, None, 1));
        tests[2].depends = vec![("T".to_string(), Some("a".to_string()))];
        let selector = Selector::new(&tests);
        let reach = Reach { tests: vec![0, 1, 2, 3], outside_tests: false, while_loading: false };
        let selections = selector.select(MutantReach::Function(&reach), &[]);

        assert_eq!(selector.select_alone(&selections[0], "T::c").unwrap().tests, [0, 2]);
        assert_eq!(selector.select_alone(&selections[0], "T::d").unwrap().tests, [3]);
        assert_eq!(selector.select_alone(&selections[0], "U::a"), None);
    }

    fn describe(selections: &[Selection<'_>]) -> Vec<(usize, bool, bool)> {
        selections.iter().map(|selection| (selection.tests.len(), selection.is_serial, selection.runs_all)).collect()
    }

    #[test]
    fn selection_runs_the_tests_that_are_not_safe_in_parallel_last() {
        let tests =
            [test("A", "a", None, 1), test("B", "a", None, 2), test("C", "a", None, 3), test("C", "b", None, 4)];
        let selector = Selector::new(&tests).with_serial_files([Path::new("/tests/B.php")]);
        let select = |tests: &[TestIndex], outside_tests| {
            let reach = Reach { tests: tests.to_vec(), outside_tests, while_loading: false };

            describe(&selector.select(MutantReach::Function(&reach), &[]))
        };

        assert_eq!(select(&[0, 2], false), [(2, false, false)]);
        assert_eq!(select(&[1], false), [(1, true, false)]);
        assert_eq!(select(&[1, 3], false), [(1, false, false), (1, true, false)]);
        assert_eq!(select(&[1, 3], true), [(1, false, false), (1, true, false), (2, false, true)]);
    }

    #[test]
    fn selection_until_a_test_has_the_tests_before_it() {
        let tests =
            [test("A", "a", None, 1), test("B", "a", None, 2), test("B", "b", None, 3), test("C", "a", None, 4)];
        let selector = Selector::new(&tests).with_serial_files([Path::new("/tests/B.php")]);
        let reach = Reach { tests: vec![0, 1, 2, 3], outside_tests: false, while_loading: false };
        let selections = selector.select(MutantReach::Function(&reach), &[]);

        let selection = selector.select_until(&selections[1], "B::a");
        assert_eq!(
            (selection.files, selection.tests, selection.is_serial),
            (vec![Path::new("/tests/B.php")], vec![1], true)
        );
        assert_eq!(selection.filter.as_deref(), Some("/^(?:B::(?:a(?: with data set .+)?))\\z/s"));

        assert_eq!(selector.select_until(&selections[0], "C::a"), selections[0]);
        assert_eq!(selector.select_until(&selections[0], "B::a"), selections[0]);
    }

    #[test]
    fn selection_has_the_next_tests_of_a_class_when_a_test_leaves_files() {
        let mut tests =
            [test("A", "a", None, 1), test("A", "b", None, 1), test("A", "c", None, 1), test("B", "a", None, 1)];
        tests[1].leaves_files = true;

        assert_eq!(select(&tests, &[0]).2, 1);
        assert_eq!(select(&tests, &[1]).2, 2);
        assert_eq!(select(&tests, &[2, 3]).2, 2);
    }

    #[test]
    fn selection_is_serial_for_tests_that_depend_on_serial_tests() {
        let mut tests =
            [test("A", "a", None, 1), test("B", "a", None, 1), test("C", "a", None, 1), test("D", "a", None, 1)];
        tests[1].depends = vec![("A".to_string(), Some("a".to_string()))];
        tests[2].depends = vec![("B".to_string(), None)];
        let selector = Selector::new(&tests).with_serial_files([Path::new("/tests/B.php")]);

        let files: Vec<&Path> = selector.get_serial_files().iter().copied().collect();
        assert_eq!(files, [Path::new("/tests/B.php"), Path::new("/tests/C.php")]);

        let reach = Reach { tests: vec![0, 3], outside_tests: false, while_loading: false };
        let selections = selector.select(MutantReach::Function(&reach), &[]);
        assert_eq!(describe(&selections), [(2, false, false), (3, true, false)]);
    }

    #[test]
    fn selection_drops_the_data_sets_when_the_command_line_has_no_room_for_them() {
        let tests: Vec<Test> = (0..3).map(|index| test("T", "a", Some(&format!("\"{index}\"")), 1)).collect();
        let reach = Reach { tests: vec![0, 1], outside_tests: false, while_loading: false };
        let get_filter = |room| {
            let selector = Selector::new(&tests).with_filter_room(room);

            selector.select(MutantReach::Function(&reach), &[]).remove(0).filter
        };

        let precise = get_filter(usize::MAX).unwrap();
        let length = crate::selection::get_argument_length(&precise);
        assert_eq!(length, precise.len() + precise.matches(['"', '\\']).count() + 2);
        assert_eq!(get_filter(length), Some(precise));
        assert_eq!(get_filter(length - 1).unwrap(), r"/^(?:T::(?:a(?: with data set .+)?))\z/s");
    }
}
