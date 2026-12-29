use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::OnceLock;

use mago_database::ReadDatabase;
use mago_database::file::File;
use mago_database::file::FileId;
use mago_mutator::mutant::Mutant;
use mago_orchestrator::OrchestratorError;
use mago_reporting::CompiledIgnoreSet;
use mago_reporting::Issue;
use mago_reporting::IssueCollection;
use mago_reporting::Level;
use mago_reporting::baseline::Baseline;
use mago_span::Span;
use mago_syntax::settings::ParserSettings;

use crate::pragma::has_pragmas;
use crate::pragma::is_pragma_report;
use crate::pragma::without_pragmas;
use crate::shape::remove_shape_reports;

/// Decides which issues of a mutated project kill the mutant.
#[derive(Debug)]
pub(crate) struct IssuePolicy {
    pub minimum_fail_level: Level,
    pub ignore_set: CompiledIgnoreSet,
    pub baseline: Option<Baseline>,
    pub parser_settings: ParserSettings,
}

/// Identifies an issue of a file by its code and its place, and not by its message.
///
/// A mutant changes the types, the operators, and the literals in the message of an issue that the original code
/// already has.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
struct IssueKey {
    code: Option<String>,
    /// The start and the end in the original file, or `None` for an issue without a position.
    place: Option<(u32, u32)>,
}

/// A version of a mutated file.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum FileVersion {
    Original,
    Mutated,
}

/// The range of a file that a mutant replaces.
///
/// The two versions of the text in the range have no common positions, so all positions in it are one place. A position
/// before the range is the same in both versions, and a position after it moves by the difference in length.
#[derive(Debug, Clone, Copy)]
pub(crate) struct MutatedRange {
    pub file_id: FileId,
    pub start: u32,
    pub original_end: u32,
    pub mutated_end: u32,
    /// The name of the mutator that writes the range.
    pub mutator: &'static str,
}

/// The issues at the fail level of one version of the project, or of one file.
#[derive(Debug, Default)]
pub(crate) struct FailingIssues(HashMap<Option<FileId>, Vec<FailingIssue>>);

#[derive(Debug)]
struct FailingIssue {
    code: Option<String>,
    span: Option<Span>,
    message: String,
}

impl MutatedRange {
    pub fn new(mutant: &Mutant) -> Self {
        let start = mutant.span.start.offset;

        Self {
            file_id: mutant.file_id,
            start,
            original_end: mutant.span.end.offset,
            mutated_end: start + mutant.replacement.len() as u32,
            mutator: mutant.mutator,
        }
    }

    fn get_key(&self, code: Option<&String>, span: Option<Span>, version: FileVersion) -> IssueKey {
        let end = if version == FileVersion::Original { self.original_end } else { self.mutated_end };
        let get_original_offset = |offset: u32| {
            if offset < self.start {
                offset
            } else if offset <= end {
                self.start
            } else {
                offset - end + self.original_end
            }
        };

        IssueKey {
            code: code.cloned(),
            place: span.map(|span| {
                if span.file_id == self.file_id {
                    (get_original_offset(span.start.offset), get_original_offset(span.end.offset))
                } else {
                    (span.start.offset, span.end.offset)
                }
            }),
        }
    }
}

impl FailingIssues {
    /// Returns the messages of the issues of a file for each key.
    fn get_messages(
        &self,
        file_id: Option<FileId>,
        range: &MutatedRange,
        version: FileVersion,
    ) -> HashMap<IssueKey, Vec<&str>> {
        let mut messages: HashMap<IssueKey, Vec<&str>> = HashMap::new();
        for issue in self.0.get(&file_id).into_iter().flatten() {
            messages.entry(range.get_key(issue.code.as_ref(), issue.span, version)).or_default().push(&issue.message);
        }

        messages
    }
}

impl IssuePolicy {
    /// Collects the issues that make the command of the analyzer fail, before the baseline applies.
    pub fn collect<'issue>(
        &self,
        issues: impl IntoIterator<Item = &'issue Issue>,
        get_file: impl Fn(FileId) -> Option<Arc<File>>,
    ) -> FailingIssues {
        let mut failing_issues = FailingIssues::default();
        for issue in issues {
            if self.is_failure(issue, &get_file) {
                let span = get_span(issue);
                failing_issues.0.entry(span.map(|span| span.file_id)).or_default().push(FailingIssue {
                    code: issue.code.clone(),
                    span,
                    message: issue.message.to_string(),
                });
            }
        }

        failing_issues
    }

    /// Returns the code of the most severe new issue of the mutated project, or `None` if no issue is new.
    ///
    /// An issue is new when the mutated project has more issues with its code at its place than the original project,
    /// and the baseline does not contain it. The first condition keeps an issue that only moves away from its line in a
    /// strict baseline from being new.
    ///
    /// `collect_unsuppressed` collects the issues of one version of the mutated file without the effect of its pragmas.
    /// It runs only when the mutated file has a new issue.
    pub fn get_kill(
        &self,
        original: &FailingIssues,
        issues: IssueCollection,
        range: &MutatedRange,
        get_file: impl Fn(FileId) -> Option<Arc<File>>,
        mut collect_unsuppressed: impl FnMut(FileVersion) -> Result<Arc<FailingIssues>, OrchestratorError>,
    ) -> Result<Option<String>, OrchestratorError> {
        let mut issues_by_file: BTreeMap<Option<FileId>, Vec<Issue>> = BTreeMap::new();
        for issue in issues {
            if self.is_failure(&issue, &get_file) {
                issues_by_file.entry(get_span(&issue).map(|span| span.file_id)).or_default().push(issue);
            }
        }

        let mut kills = Vec::new();
        for (file_id, issues) in issues_by_file {
            let known = original.get_messages(file_id, range, FileVersion::Original);
            let (known_issues, mut new_issues) = split_new_issues(issues, known.clone(), range);
            if file_id == Some(range.file_id)
                && let Some(file) = get_file(range.file_id)
            {
                remove_shape_reports(&mut new_issues, range, &file, self.parser_settings);
            }

            if file_id == Some(range.file_id) && !new_issues.is_empty() {
                remove_uncovered_issues(&mut new_issues, &known, range, &mut collect_unsuppressed)?;
            }

            kills.extend(self.filter_baseline(known_issues, new_issues, file_id.and_then(&get_file)));
        }

        kills.sort_by_cached_key(|issue| {
            let offset = issue.primary_span().map(|span| span.start.offset);

            (Reverse(issue.level), offset, issue.code.clone())
        });

        Ok(kills.first().map(get_code))
    }

    fn is_failure(&self, issue: &Issue, get_file: impl Fn(FileId) -> Option<Arc<File>>) -> bool {
        issue.level >= self.minimum_fail_level
            && !is_pragma_report(issue)
            && !self.ignore_set.is_ignored(issue, |file_id| {
                get_file(file_id).map(|file| String::from_utf8_lossy(&file.name).into_owned())
            })
    }

    /// Returns the new issues of a file that the baseline does not contain.
    ///
    /// A loose baseline has a number of issues for each message, and the known issues of the file use it first.
    fn filter_baseline(&self, known_issues: Vec<Issue>, new_issues: Vec<Issue>, file: Option<Arc<File>>) -> Vec<Issue> {
        let Some(baseline) = self.baseline.as_ref().filter(|_| !new_issues.is_empty()) else {
            return new_issues;
        };

        let database = file.map_or_else(ReadDatabase::empty, |file| ReadDatabase::single(copy_file(&file)));
        let remaining_known = baseline.filter_issues(IssueCollection::from(known_issues.clone()), &database).len();
        let issues = IssueCollection::from(known_issues.into_iter().chain(new_issues));

        baseline.filter_issues(issues, &database).into_iter().skip(remaining_known).collect()
    }
}

/// Collects the issues of one version of a mutated file without the effect of its pragmas.
///
/// `collect` runs the analyzer on a file. The issues of the original file go to `known_original`, for its other mutants.
pub(crate) fn collect_unsuppressed(
    version: FileVersion,
    original_file: &File,
    mutated_file: &File,
    known_original: &OnceLock<Arc<FailingIssues>>,
    collect: impl FnOnce(&Arc<File>) -> Result<FailingIssues, OrchestratorError>,
) -> Result<Arc<FailingIssues>, OrchestratorError> {
    if !has_pragmas(original_file) {
        return Ok(Arc::default());
    }

    match (version, known_original.get()) {
        (FileVersion::Mutated, _) => Ok(Arc::new(collect(&Arc::new(without_pragmas(mutated_file)))?)),
        (FileVersion::Original, Some(issues)) => Ok(Arc::clone(issues)),
        (FileVersion::Original, None) => {
            let issues = Arc::new(collect(&Arc::new(without_pragmas(original_file)))?);

            Ok(Arc::clone(known_original.get_or_init(|| issues)))
        }
    }
}

/// Splits the issues of a mutated project into the ones that the original project also has, and the new ones.
///
/// `known` has the messages of the issues of the original project. If only some of the issues at a place are new, the ones
/// with another message are. A known issue gets its message in the original project, because a loose baseline compares it.
fn split_new_issues(
    issues: Vec<Issue>,
    mut known: HashMap<IssueKey, Vec<&str>>,
    range: &MutatedRange,
) -> (Vec<Issue>, Vec<Issue>) {
    let get_key = |issue: &Issue| range.get_key(issue.code.as_ref(), get_span(issue), FileVersion::Mutated);

    let (mut known_issues, issues): (Vec<_>, Vec<_>) = issues.into_iter().partition(|issue| {
        known.get_mut(&get_key(issue)).is_some_and(|messages| {
            let position = messages.iter().position(|message| *message == issue.message);

            position.map(|position| messages.swap_remove(position)).is_some()
        })
    });
    let mut new_issues = Vec::new();
    for mut issue in issues {
        match known.get_mut(&get_key(&issue)).and_then(Vec::pop) {
            Some(message) => {
                issue.message = message.to_string().into();
                known_issues.push(issue);
            }
            None => new_issues.push(issue),
        }
    }

    (known_issues, new_issues)
}

/// Removes the issues of the mutated file that a pragma suppressed before the mutation.
///
/// They are not new, but the mutation took the pragma away from them. They stay if another issue with the same code is
/// new, because that issue can have taken the pragma.
fn remove_uncovered_issues(
    new_issues: &mut Vec<Issue>,
    original: &HashMap<IssueKey, Vec<&str>>,
    range: &MutatedRange,
    mut collect_unsuppressed: impl FnMut(FileVersion) -> Result<Arc<FailingIssues>, OrchestratorError>,
) -> Result<(), OrchestratorError> {
    let get_count = |issues: &HashMap<IssueKey, Vec<&str>>, key: &IssueKey| issues.get(key).map_or(0, Vec::len);

    let original_issues = collect_unsuppressed(FileVersion::Original)?;
    let original_unsuppressed = original_issues.get_messages(Some(range.file_id), range, FileVersion::Original);
    let had_pragma = |issue: &Issue| {
        let key = range.get_key(issue.code.as_ref(), get_span(issue), FileVersion::Mutated);

        get_count(&original_unsuppressed, &key) > get_count(original, &key)
    };
    if !new_issues.iter().any(had_pragma) {
        return Ok(());
    }

    let mutated_issues = collect_unsuppressed(FileVersion::Mutated)?;
    let mutated_unsuppressed = mutated_issues.get_messages(Some(range.file_id), range, FileVersion::Mutated);
    let new_codes: HashSet<Option<&str>> = mutated_unsuppressed
        .iter()
        .filter(|&(key, messages)| messages.len() > get_count(&original_unsuppressed, key))
        .map(|(key, _)| key.code.as_deref())
        .collect();

    new_issues.retain(|issue| !had_pragma(issue) || new_codes.contains(&issue.code.as_deref()));

    Ok(())
}

fn get_span(issue: &Issue) -> Option<Span> {
    issue.primary_annotation().or_else(|| issue.annotations.first()).map(|annotation| annotation.span)
}

fn get_code(issue: &Issue) -> String {
    issue.code.clone().unwrap_or_else(|| "unknown".to_string())
}

fn copy_file(file: &File) -> File {
    File::new(file.name.clone(), file.file_type, file.path.clone(), file.contents.clone())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::borrow::Cow;
    use std::ops::Range;

    use pretty_assertions::assert_eq;

    use mago_allocator::LocalArena;
    use mago_database::GlobSettings;
    use mago_database::file::FileType;
    use mago_mutator::mutated_file::generate_all;
    use mago_mutator::registry::MutatorRegistry;
    use mago_names::resolver::NameResolver;
    use mago_php_version::PHPVersion;
    use mago_reporting::Annotation;
    use mago_reporting::IgnoreEntry;
    use mago_reporting::baseline::BaselineVariant;
    use mago_semantics::SemanticsChecker;
    use mago_span::Position;
    use mago_syntax::parser::parse_file_with_settings;

    use super::*;

    const SOURCE: &str = "<?php\n\na();\nb();\nc();\n";

    const MUTATED_SOURCE: &str = indoc::indoc! {"
        <?php

        namespace App;

        // @mago-expect lint:no-eval
        eval('return 1 + 2;');

        abstract class A
        {
            private int $a = 1;

            abstract public function m(): int;

            protected function n(int $b): int
            {
                foreach ([1, 2] as $c) {
                    if ($c > $b && $this->a === 1) {
                        continue;
                    }

                    @\\unlink('a');
                    echo $c;
                }

                // @mago-ignore lint:no-error-control-operator
                @\\unlink('b');
                switch ($b) {
                    case 1:
                        break;
                    default:
                        $b++;
                }

                $sum = fn(int $c) => $c + $b;
                $password = 'secret' . $sum(1);

                return $password === '' ? 1 : -$b;
            }
        }
    "};

    fn file(contents: &'static str) -> Arc<File> {
        Arc::new(File::new(Cow::Borrowed(b"src/a.php"), FileType::Host, None, Cow::Borrowed(contents.as_bytes())))
    }

    fn issue(level: Level, code: &str, message: &'static str, offset: u32) -> Issue {
        issue_at(level, code, message, file("").id, offset..offset + 1)
    }

    fn issue_at(level: Level, code: &str, message: &'static str, file_id: FileId, range: Range<u32>) -> Issue {
        let span = Span::new(file_id, Position::new(range.start), Position::new(range.end));

        Issue::new(level, message).with_code(code).with_annotation(Annotation::primary(span))
    }

    fn error(code: &str, message: &'static str, range: Range<u32>) -> Issue {
        issue_at(Level::Error, code, message, file("").id, range)
    }

    fn policy(baseline: Option<Baseline>) -> IssuePolicy {
        IssuePolicy {
            minimum_fail_level: Level::Warning,
            ignore_set: CompiledIgnoreSet::default(),
            baseline,
            parser_settings: ParserSettings::default(),
        }
    }

    /// Takes the issues of a mutant that puts five bytes before the first statement.
    fn kill(policy: &IssuePolicy, original: &[Issue], mutated: &[Issue]) -> Option<String> {
        kill_with_pragmas(policy, [original, original], [mutated, mutated])
    }

    /// Takes the issues of each version with the effect of the pragmas, and then the ones without it.
    fn kill_with_pragmas(policy: &IssuePolicy, original: [&[Issue]; 2], mutated: [&[Issue]; 2]) -> Option<String> {
        kill_in_range(policy, original, mutated, 6..6, 5)
    }

    /// Takes the issues of a mutant that replaces a range with a text of another length.
    fn kill_of(original: &[Issue], mutated: &[Issue], range: Range<u32>, length: u32) -> Option<String> {
        kill_in_range(&policy(None), [original, original], [mutated, mutated], range, length)
    }

    fn kill_in_range(
        policy: &IssuePolicy,
        [original, original_unsuppressed]: [&[Issue]; 2],
        [mutated, mutated_unsuppressed]: [&[Issue]; 2],
        range: Range<u32>,
        length: u32,
    ) -> Option<String> {
        let get_file = |_| Some(file(SOURCE));
        let range = MutatedRange {
            file_id: file(SOURCE).id,
            start: range.start,
            original_end: range.end,
            mutated_end: range.start + length,
            mutator: "swap-arithmetic-operator",
        };
        let original = policy.collect(original, get_file);
        let issues = IssueCollection::from(mutated.to_vec());
        let kill = policy.get_kill(&original, issues, &range, get_file, |version| {
            let issues = if version == FileVersion::Original { original_unsuppressed } else { mutated_unsuppressed };

            Ok(Arc::new(policy.collect(issues, get_file)))
        });

        kill.unwrap()
    }

    fn killed_by(code: &str) -> Option<String> {
        Some(code.to_string())
    }

    #[test]
    fn an_issue_that_moves_with_its_code_is_not_new() {
        let original = [issue(Level::Error, "x", "Message.", 7)];

        assert_eq!(kill(&policy(None), &original, &[issue(Level::Error, "x", "Message.", 12)]), None);
        assert_eq!(kill(&policy(None), &original, &[]), None);
    }

    #[test]
    fn an_issue_with_another_message_is_not_new() {
        let original = [issue(Level::Error, "x", "Left operand in `>=` has type `mixed`.", 7)];
        let mutated = [issue(Level::Error, "x", "Left operand in `>` has type `mixed`.", 12)];

        assert_eq!(kill(&policy(None), &original, &mutated), None);
    }

    #[test]
    fn an_issue_is_new_when_its_code_place_or_count_differs() {
        let original = [issue(Level::Error, "x", "Message.", 7)];
        let same = issue(Level::Error, "x", "Message.", 12);

        assert_eq!(kill(&policy(None), &original, &[issue(Level::Error, "y", "Message.", 12)]), killed_by("y"));
        assert_eq!(kill(&policy(None), &original, &[issue(Level::Error, "x", "Message.", 7)]), killed_by("x"));
        assert_eq!(
            kill(&policy(None), &original, &[same.clone(), issue(Level::Error, "x", "Message.", 17)]),
            killed_by("x")
        );
        assert_eq!(kill(&policy(None), &original, &[same.clone(), same]), killed_by("x"));
    }

    #[test]
    fn the_issue_with_another_message_is_the_new_one() {
        let policy = policy(None);
        let original = policy.collect(&[error("x", "Known.", 7..8)], |_| None);
        let range = MutatedRange {
            file_id: file(SOURCE).id,
            start: 0,
            original_end: 0,
            mutated_end: 0,
            mutator: "swap-arithmetic-operator",
        };
        for messages in [["Known.", "Other."], ["Other.", "Known."]] {
            let known = original.get_messages(Some(range.file_id), &range, FileVersion::Original);
            let issues = messages.map(|message| error("x", message, 7..8)).to_vec();
            let (_, new_issues) = split_new_issues(issues, known, &range);

            assert_eq!(new_issues.iter().map(|issue| &*issue.message).collect::<Vec<_>>(), ["Other."]);
        }
    }

    #[test]
    fn issues_around_the_mutated_range_keep_their_place() {
        for (original, mutated) in [(2..5, 2..5), (30..33, 28..31), (2..30, 2..28), (2..10, 2..10), (20..30, 18..28)] {
            let known = [error("x", "Message.", original)];

            assert_eq!(kill_of(&known, &[error("x", "Other.", mutated.clone())], 10..20, 8), None);
            assert!(kill_of(&known, &[error("x", "Message.", mutated.start + 1..mutated.end)], 10..20, 8).is_some());
        }
    }

    #[test]
    fn all_code_in_the_mutated_range_is_one_place() {
        let known = [error("x", "Left operand.", 10..13)];
        assert_eq!(kill_of(&known, &[error("x", "Right operand.", 14..17)], 10..17, 7), None);
        assert_eq!(kill_of(&known, &[error("x", "Whole.", 10..17)], 10..17, 7), None);

        let both = [error("x", "Left operand.", 10..13), error("x", "Right operand.", 14..17)];
        assert_eq!(kill_of(&known, &both, 10..17, 7), killed_by("x"));
        assert_eq!(kill_of(&known, &[error("x", "Message.", 18..20)], 10..17, 7), killed_by("x"));
        assert_eq!(kill_of(&known, &[error("x", "Message.", 6..9)], 10..17, 7), killed_by("x"));
    }

    #[test]
    fn an_operand_keeps_its_place_without_its_operator() {
        for known in [10..13, 11..13] {
            assert_eq!(kill_of(&[error("x", "Known.", known)], &[error("x", "Other.", 10..12)], 10..11, 0), None);
        }
    }

    #[test]
    fn an_issue_that_rises_to_the_fail_level_kills() {
        let help = [issue(Level::Help, "x", "Message.", 7)];
        let warning = [issue(Level::Warning, "x", "Message.", 7)];
        let mutated = [issue(Level::Error, "x", "Message.", 12)];

        assert_eq!(kill(&policy(None), &help, &mutated), killed_by("x"));
        assert_eq!(kill(&policy(None), &warning, &mutated), None);
    }

    #[test]
    fn issues_of_other_files_have_their_own_positions() {
        let other = FileId::new(b"src/b.php");
        let known = [issue_at(Level::Error, "x", "Message.", other, 15..16)];

        for (range, code) in [(15..16, None), (17..18, killed_by("x")), (12..13, killed_by("x"))] {
            let mutated = [issue_at(Level::Error, "x", "Other.", other, range)];

            assert_eq!(kill_of(&known, &mutated, 10..20, 12), code);
        }

        assert!(kill_of(&known, &[error("x", "Message.", 15..16)], 10..20, 12).is_some());
    }

    #[test]
    fn only_the_primary_annotation_gives_the_place() {
        let annotate = |issue: Issue, offset| {
            let span = Span::new(file("").id, Position::new(offset), Position::new(offset + 1));

            issue.with_annotation(Annotation::secondary(span))
        };
        let known = [annotate(error("x", "Message.", 7..8), 2)];

        assert_eq!(kill_of(&known, &[annotate(error("x", "Message.", 7..8), 4)], 10..20, 8), None);
        assert!(kill_of(&known, &[annotate(error("x", "Message.", 4..5), 2)], 10..20, 8).is_some());
    }

    #[test]
    fn the_most_severe_issue_gives_the_code() {
        let mutated = [
            issue(Level::Warning, "a", "Message.", 7),
            issue(Level::Error, "c", "Message.", 17),
            issue(Level::Error, "b", "Message.", 12),
        ];

        assert_eq!(kill(&policy(None), &[], &mutated), killed_by("b"));
    }

    #[test]
    fn issues_below_the_fail_level_do_not_kill() {
        assert_eq!(kill(&policy(None), &[], &[issue(Level::Help, "x", "Message.", 7)]), None);
    }

    #[test]
    fn ignored_issues_do_not_kill() {
        let entries = [IgnoreEntry::Code("x".to_string())];
        let policy =
            IssuePolicy { ignore_set: CompiledIgnoreSet::compile(&entries, GlobSettings::default()), ..policy(None) };

        assert_eq!(kill(&policy, &[], &[issue(Level::Error, "x", "Message.", 7)]), None);
        assert!(kill(&policy, &[], &[issue(Level::Error, "y", "Message.", 7)]).is_some());
    }

    #[test]
    fn a_loose_baseline_allows_the_issues_that_it_counts() {
        let database = ReadDatabase::single(copy_file(&file(SOURCE)));
        let known = issue(Level::Error, "x", "Message.", 7);
        let baseline =
            Baseline::generate_from_issues(&IssueCollection::from([known.clone()]), &database, BaselineVariant::Loose);
        let policy = policy(Some(baseline));
        let same = issue(Level::Error, "x", "Message.", 12);
        let other = issue(Level::Error, "x", "Message.", 17);

        assert_eq!(kill(&policy, &[], std::slice::from_ref(&same)), None);
        assert_eq!(kill(&policy, std::slice::from_ref(&known), std::slice::from_ref(&same)), None);
        assert!(kill(&policy, std::slice::from_ref(&known), &[same.clone(), same.clone()]).is_some());
        assert!(kill(&policy, std::slice::from_ref(&known), &[other.clone(), same]).is_some());
        assert_eq!(kill(&policy, &[known], &[issue(Level::Error, "x", "Other.", 12)]), None);
        assert_eq!(kill(&policy, &[], &[other]), None);
    }

    #[test]
    fn a_known_issue_with_another_message_keeps_its_place_in_a_loose_baseline() {
        let database = ReadDatabase::single(copy_file(&file(SOURCE)));
        let known = issue(Level::Error, "x", "Message.", 7);
        let issues = IssueCollection::from([known.clone()]);
        let baseline = Baseline::generate_from_issues(&issues, &database, BaselineVariant::Loose);
        let mutated = [issue(Level::Error, "x", "Other.", 12), issue(Level::Error, "x", "Message.", 17)];

        assert_eq!(kill(&policy(Some(baseline)), &[known], &mutated), killed_by("x"));
    }

    #[test]
    fn an_issue_that_moves_away_from_a_strict_baseline_is_not_new() {
        let database = ReadDatabase::single(copy_file(&file(SOURCE)));
        let known = issue(Level::Error, "x", "Message.", 7);
        let baseline =
            Baseline::generate_from_issues(&IssueCollection::from([known.clone()]), &database, BaselineVariant::Strict);
        let policy = policy(Some(baseline));

        assert_eq!(kill(&policy, std::slice::from_ref(&known), &[issue(Level::Error, "x", "Message.", 12)]), None);
        assert_eq!(kill(&policy, &[], std::slice::from_ref(&known)), None);
        assert!(kill(&policy, &[known], &[issue(Level::Error, "x", "Other.", 17)]).is_some());
    }

    #[test]
    fn reports_of_pragmas_do_not_kill() {
        let policy = IssuePolicy { minimum_fail_level: Level::Note, ..policy(None) };
        let reports = [
            issue(Level::Warning, "unfulfilled-expect", "This pragma was not used and may be removed.", 7),
            issue(Level::Note, "unused-pragma", "This pragma was not used and may be removed.", 12),
        ];
        let [expect, ignore] = reports.clone();

        assert_eq!(kill(&policy, &[], &reports), None);
        assert_eq!(kill(&policy, &[], &[expect, issue(Level::Note, "x", "Message.", 17), ignore]), killed_by("x"));
    }

    #[test]
    fn issues_that_lose_their_pragma_do_not_kill() {
        let known = [issue(Level::Error, "x", "Message.", 7)];
        for message in ["Message.", "Other."] {
            let shown = [issue(Level::Error, "x", message, 12)];
            assert_eq!(kill_with_pragmas(&policy(None), [&[], &known], [&shown, &shown]), None);

            let mutated = [shown[0].clone(), issue(Level::Error, "y", "Message.", 12)];
            assert_eq!(kill_with_pragmas(&policy(None), [&[], &known], [&mutated, &mutated]), killed_by("y"));
        }
    }

    #[test]
    fn an_issue_that_takes_the_pragma_of_another_one_kills() {
        let known = [issue(Level::Error, "x", "Message.", 12)];
        let shown = [issue(Level::Error, "x", "Message.", 17)];
        for message in ["Message.", "Other."] {
            let mutated = [issue(Level::Error, "x", message, 12), shown[0].clone()];

            assert_eq!(kill_with_pragmas(&policy(None), [&[], &known], [&shown, &mutated]), killed_by("x"));
        }
    }

    /// The generator rejects a mutant with a new semantic error, so the judge does not look for one.
    #[test]
    fn mutants_have_no_new_semantic_error() {
        let check = |file: &File| {
            let arena = LocalArena::new();
            let program = parse_file_with_settings(&arena, file, ParserSettings::default());
            let resolved_names = NameResolver::new(&arena).resolve(program);

            SemanticsChecker::new(PHPVersion::LATEST).check(file, program, &resolved_names)
        };
        let policy = policy(None);
        let registry = MutatorRegistry::default();
        let files = vec![file(MUTATED_SOURCE)];
        let mutated_files = generate_all(files, &registry, PHPVersion::LATEST, ParserSettings::default(), || {});
        let mutated_file = &mutated_files[0];
        assert!(!mutated_file.result.mutants.is_empty());

        let original = policy.collect(check(&mutated_file.file).iter(), |_| None);
        for mutant in &mutated_file.result.mutants {
            let issues = check(&mutant.apply(&mutated_file.file));
            let range = MutatedRange::new(mutant);
            let kill = policy.get_kill(&original, issues, &range, |_| None, |_| Ok(Arc::default())).unwrap();

            assert_eq!(kill, None);
        }
    }
}
