//! Issues for the mutants that survive.
//!
//! The code of an issue is the name of the mutator, and the message has the identifier of the mutant.

use rayon::iter::IndexedParallelIterator;
use rayon::iter::IntoParallelRefIterator;
use rayon::iter::ParallelIterator;

use mago_database::file::File;
use mago_mutator::mutant::Mutant;
use mago_mutator::mutated_file::MutatedFile;
use mago_reporting::Annotation;
use mago_reporting::Issue;
use mago_reporting::IssueCollection;
use mago_reporting::Level;

use crate::text::shorten;
use crate::verdict::Verdict;
use crate::verdict::VerdictEntry;

/// Renders the diff between a file and its changed contents.
pub type DiffRenderer<'render> = dyn Fn(&File, &[u8]) -> String + Sync + 'render;

/// Creates one issue for each mutant that survives.
pub fn create_issues(
    mutated_files: &[MutatedFile],
    verdicts: &[Vec<VerdictEntry>],
    render_diff: &DiffRenderer<'_>,
) -> IssueCollection {
    let issues: Vec<Vec<Issue>> = mutated_files
        .par_iter()
        .zip(verdicts)
        .map(|(mutated_file, verdicts)| {
            mutated_file
                .result
                .mutants
                .iter()
                .zip(verdicts)
                .filter(|(_, entry)| entry.status == Verdict::Survived)
                .map(|(mutant, entry)| create_issue(&mutated_file.file, mutant, entry, render_diff))
                .collect()
        })
        .collect();

    IssueCollection::from(issues.into_iter().flatten())
}

fn create_issue(file: &File, mutant: &Mutant, entry: &VerdictEntry, render_diff: &DiffRenderer<'_>) -> Issue {
    let Mutant { id, mutator, span, .. } = mutant;
    let original = shorten(&mutant.original);
    let replacement = shorten(&mutant.replacement);
    let change = describe_change(mutant);
    let label = match (&*original, &*replacement) {
        ("", replacement) => format!("The mutant adds `{replacement}`."),
        (_, "") => "The mutant removes this code.".to_string(),
        (_, replacement) => format!("The mutant has `{replacement}` here."),
    };
    let symbol = mutant.symbol.as_ref().map(|symbol| format!(" in `{symbol}`")).unwrap_or_default();

    let mut issue = Issue::new(Level::Warning, format!("No test fails when {change}{symbol} (mutant {id})."))
        .with_code(*mutator)
        .with_annotation(Annotation::primary(*span).with_message(label));

    if let Some(tests) = entry.selected_tests {
        issue = issue.with_note(match tests {
            1 => "1 test ran with this mutant, and it passed.".to_string(),
            tests => format!("{tests} tests ran with this mutant, and all of them passed."),
        });
    }

    issue = issue.with_note(format!("The change is:\n{}", get_hunks(file, mutant, render_diff)));

    issue.with_help(format!(
        "Add a test that fails with this change, or ignore the mutant with `@mago-ignore mutate:{mutator}`."
    ))
}

/// Describes what a mutant does to the code.
fn describe_change(mutant: &Mutant) -> String {
    match (&*shorten(&mutant.original), &*shorten(&mutant.replacement)) {
        ("", replacement) => format!("`{replacement}` is added"),
        (original, "") => format!("`{original}` is removed"),
        (original, replacement) => format!("`{original}` becomes `{replacement}`"),
    }
}

/// Returns the diff of a mutant without its header.
fn get_hunks(file: &File, mutant: &Mutant, render_diff: &DiffRenderer<'_>) -> String {
    let diff = render_diff(file, &mutant.apply(file).contents);

    diff.split_once("\n+++ modified\n").map_or(&*diff, |(_, hunks)| hunks).trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::collections::BTreeSet;
    use std::sync::Arc;

    use mago_allocator::LocalArena;
    use mago_mutator::generator::generate;
    use mago_mutator::registry::MutatorRegistry;
    use mago_names::resolver::NameResolver;
    use mago_php_version::PHPVersion;
    use mago_syntax::parser::parse_file_with_settings;
    use mago_syntax::settings::ParserSettings;
    use pretty_assertions::assert_eq;

    use super::*;

    const CODE: &str = "<?php\n\nfunction total(int $a, int $b): int\n{\n    log($a);\n\n    return $a + $b;\n}\n";

    fn mutate(mutators: &[&'static str], code: &'static str) -> MutatedFile {
        let arena = LocalArena::new();
        let file = Arc::new(File::ephemeral(Cow::Borrowed(b"src/total.php"), Cow::Borrowed(code.as_bytes())));
        let program = parse_file_with_settings(&arena, &file, ParserSettings::default());
        let names = NameResolver::new(&arena).resolve(program);
        let registry = MutatorRegistry::build(&mutators.iter().copied().collect::<BTreeSet<_>>());
        let result = generate(&registry, PHPVersion::PHP84, ParserSettings::default(), &file, program, &names);

        MutatedFile { file, has_errors: false, result }
    }

    fn entry(status: Verdict) -> VerdictEntry {
        VerdictEntry { selected_tests: Some(3), ..VerdictEntry::new(status) }
    }

    fn report(mutated_file: MutatedFile, entry: VerdictEntry) -> Vec<Issue> {
        create_issues(&[mutated_file], &[vec![entry]], &|file, contents| {
            let original = String::from_utf8_lossy(&file.contents);
            let changed = String::from_utf8_lossy(contents);

            diffy::create_patch(&original, &changed).to_string()
        })
        .into_iter()
        .collect()
    }

    #[test]
    fn issue_describes_a_survived_mutant() {
        let mutated_file = mutate(&["swap-arithmetic-operator"], CODE);
        let mutant = mutated_file.result.mutants[0].clone();
        let issues = report(mutated_file, entry(Verdict::Survived));

        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].level, Level::Warning);
        assert_eq!(issues[0].code.as_deref(), Some("swap-arithmetic-operator"));
        assert_eq!(issues[0].primary_span(), Some(mutant.span));
        assert_eq!(issues[0].message, format!("No test fails when `+` becomes `-` in `total` (mutant {}).", mutant.id));
        assert_eq!(issues[0].annotations[0].message.as_deref(), Some("The mutant has `-` here."));
        assert_eq!(
            issues[0].notes,
            [
                "3 tests ran with this mutant, and all of them passed.",
                "The change is:\n@@ -4,5 +4,5 @@\n {\n     log($a);\n\n-    return $a + $b;\n+    return $a - $b;\n }",
            ]
        );
        assert_eq!(
            issues[0].help.as_deref(),
            Some(
                "Add a test that fails with this change, or ignore the mutant with `@mago-ignore mutate:swap-arithmetic-operator`."
            )
        );
    }

    #[test]
    fn issue_describes_removed_code() {
        let mutated_file = mutate(&["remove-call"], CODE);
        let issues = report(mutated_file, entry(Verdict::Survived));

        assert!(issues[0].message.starts_with("No test fails when `log($a);` is removed in `total` (mutant "));
        assert_eq!(issues[0].annotations[0].message.as_deref(), Some("The mutant removes this code."));
    }

    #[test]
    fn issues_are_only_for_survived_mutants() {
        let count = |status| report(mutate(&["swap-arithmetic-operator"], CODE), entry(status)).len();

        assert_eq!(count(Verdict::Survived), 1);
        for verdict in [
            Verdict::KilledByTests,
            Verdict::KilledByAnalyzer,
            Verdict::TimedOut,
            Verdict::Error,
            Verdict::Unstable,
            Verdict::NotCovered,
        ] {
            assert_eq!(count(verdict), 0, "{verdict:?}");
        }
    }
}
