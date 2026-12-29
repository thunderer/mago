//! Suppression pragmas in the file of a mutant.
//!
//! A pragma belongs to the code that its author saw, and a mutant changes that code without its comments.

use std::borrow::Cow;

use mago_allocator::LocalArena;
use mago_database::file::File;
use mago_mutator::mutant::Mutant;
use mago_reporting::Issue;
use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::cst::Node;
use mago_syntax::parser::parse_file_with_settings;
use mago_syntax::settings::ParserSettings;

/// The start of each suppression pragma.
const PRAGMAS: [&[u8]; 2] = [b"@mago-ignore", b"@mago-expect"];

/// The position in a pragma of the byte that [`hide`] replaces.
const HIDDEN_BYTE: usize = b"@mago-".len();

/// The codes of the issues that report a pragma without an issue to suppress.
const REPORT_CODES: [&str; 2] = ["unfulfilled-expect", "unused-pragma"];

/// Whether an issue reports a pragma, and not the code of the project.
pub(crate) fn is_pragma_report(issue: &Issue) -> bool {
    issue.code.as_deref().is_some_and(|code| REPORT_CODES.contains(&code))
}

pub(crate) fn has_pragmas(file: &File) -> bool {
    find_pragmas(&file.contents).next().is_some()
}

/// Returns the file without the effect of its pragmas. Every other byte keeps its position.
pub(crate) fn without_pragmas(file: &File) -> File {
    let mut contents = file.contents.to_vec();
    hide(&mut contents);

    copy_with(file, contents)
}

/// Returns the mutated file for the analyzer.
///
/// A mutant that removes a statement, an element of an array, an arm of a `match`, or a `case` leaves the comments
/// above it in the code. The pragmas in them have no effect here, because they would otherwise suppress an issue of the code
/// after it.
pub(crate) fn apply(mutant: &Mutant, file: &File, parser_settings: ParserSettings) -> File {
    let mutated = mutant.apply(file);
    if !mutant.replacement.is_empty() || !has_pragmas(file) {
        return mutated;
    }

    let arena = LocalArena::new();
    let program = parse_file_with_settings(&arena, file, parser_settings);
    if !removes_part(Node::Program(program), mutant.span) {
        return mutated;
    }

    let end = mutant.span.start.offset as usize;
    let mut start = end;
    for comment in program.trivia.iter().rev().filter(|trivia| trivia.kind.is_comment()) {
        let span = comment.span();
        let (comment_start, comment_end) = (span.start.offset as usize, span.end.offset as usize);
        if comment_end > start {
            continue;
        }

        let line = file.contents[..comment_start].split(|&byte| byte == b'\n').next_back().unwrap_or_default();
        if !line.trim_ascii().is_empty() || !file.contents[comment_end..start].trim_ascii().is_empty() {
            break;
        }

        start = comment_start;
    }

    let mut contents = mutated.contents.to_vec();
    hide(&mut contents[start..end]);

    copy_with(&mutated, contents)
}

/// Determines whether a range starts with a part of the code that can have comments of its own, and contains all of it.
fn removes_part(node: Node<'_, '_>, range: Span) -> bool {
    let span = node.span();
    let start = range.start.offset;
    if !(span.start.offset..span.end.offset).contains(&start) {
        return false;
    }

    let is_part = matches!(node, Node::Statement(_) | Node::ArrayElement(_) | Node::MatchArm(_) | Node::SwitchCase(_));
    let mut result = is_part && span.start == range.start && span.end.offset <= range.end.offset;
    node.visit_children(|child| result = result || removes_part(child, range));

    result
}

fn copy_with(file: &File, contents: Vec<u8>) -> File {
    File::new(file.name.clone(), file.file_type, file.path.clone(), Cow::Owned(contents))
}

fn hide(contents: &mut [u8]) {
    let positions: Vec<usize> = find_pragmas(contents).collect();
    for position in positions {
        contents[position + HIDDEN_BYTE] = b'x';
    }
}

fn find_pragmas(contents: &[u8]) -> impl Iterator<Item = usize> {
    contents
        .windows(PRAGMAS[0].len())
        .enumerate()
        .filter(|(_, text)| PRAGMAS.contains(text))
        .map(|(position, _)| position)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::sync::Arc;

    use pretty_assertions::assert_eq;

    use mago_database::file::FileType;
    use mago_mutator::mutated_file::generate_all;
    use mago_mutator::registry::MutatorRegistry;
    use mago_php_version::PHPVersion;

    use super::*;

    fn file(contents: &str) -> File {
        File::new(Cow::Borrowed(b"a.php"), FileType::Host, None, Cow::Owned(contents.as_bytes().to_vec()))
    }

    /// Returns the file with the mutant that changes `original`.
    fn apply_to(contents: &str, original: &str) -> String {
        let registry = MutatorRegistry::default();
        let files = vec![Arc::new(file(contents))];
        let mutated_files = generate_all(files, &registry, PHPVersion::LATEST, ParserSettings::default(), || {});
        let mutant = mutated_files[0].result.mutants.iter().find(|mutant| mutant.original == original.as_bytes());
        let mutated = apply(mutant.unwrap(), &mutated_files[0].file, ParserSettings::default());

        String::from_utf8(mutated.contents.to_vec()).unwrap()
    }

    #[test]
    fn pragmas_go_with_the_statement_below_them() {
        assert_eq!(
            apply_to(
                "<?php\n// @mago-expect lint:a\nz();\n/** @mago-ignore lint:a */\n\n# @mago-expect lint:b\na();\nb();",
                "a();",
            ),
            "<?php\n// @mago-expect lint:a\nz();\n/** @mago-xgnore lint:a */\n\n# @mago-xxpect lint:b\n\nb();"
        );
    }

    #[test]
    fn pragmas_go_with_the_part_below_them() {
        for (part, contents) in [
            ("g($a),\n    ", "$a = [\n    // @mago-ignore lint:a\n    g($a),\n    h($b),\n];"),
            (
                "1 => g($a),\n    ",
                "$a = match ($a) {\n    // @mago-ignore lint:a\n    1 => g($a),\n    default => 2,\n};",
            ),
            ("case 1:", "switch ($a) {\n    // @mago-ignore lint:a\n    case 1:\n    case 2: g(); break;\n}"),
        ] {
            let contents = format!("<?php\n{contents}");
            let expected = contents.replace(part, "").replace("@mago-ignore", "@mago-xgnore");

            assert_eq!(apply_to(&contents, part), expected);
        }
    }

    #[test]
    fn pragmas_of_other_code_stay() {
        let contents = "<?php\nz(); // @mago-expect lint:a\na(); // @mago-expect lint:b\n// @mago-ignore lint:a\nb();";
        assert_eq!(apply_to(contents, "a();"), contents.replace("a();", ""));

        let contents = "<?php\n// @mago-expect lint:a\n$a = 1 + $b;";
        assert_eq!(apply_to(contents, "+"), contents.replace('+', "-"));

        let contents = "<?php\n$a = match ($a) {\n    // @mago-ignore lint:a\n    1, 2 => g(),\n    default => 3,\n};";
        assert_eq!(apply_to(contents, "1, "), contents.replace("1, ", ""));
    }

    #[test]
    fn hidden_pragmas_keep_the_positions() {
        let file = file("<?php // @mago-expect lint:a\n/* @mago-ignore all */ /* @mago-format-ignore */");
        let hidden = without_pragmas(&file);

        assert!(has_pragmas(&file) && !has_pragmas(&hidden));
        assert_eq!((file.id, &file.lines), (hidden.id, &hidden.lines));
        assert_eq!(
            &*hidden.contents,
            b"<?php // @mago-xxpect lint:a\n/* @mago-xgnore all */ /* @mago-format-ignore */"
        );
    }
}
