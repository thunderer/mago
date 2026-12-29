use mago_allocator::Arena;
use mago_collector::pragma::Pragma;
use mago_database::file::File;
use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::comments::comment_lines;
use mago_syntax::cst::Node;
use mago_syntax::cst::Program;
use mago_syntax::cst::Trivia;

const PRAGMA: &str = "@mago-ignore";
const CATEGORY: &str = "mutate";
const CATEGORIES: &[&str] = &[CATEGORY];
const ALL: &str = "all";

/// The comments of a file that exclude a part of it from mutation.
#[derive(Debug, Default)]
pub(crate) struct IgnoreComments {
    marks: Vec<IgnoreMark>,
}

#[derive(Debug)]
struct IgnoreMark {
    /// The code that the mark applies to, or `None` if no code follows the comment.
    scope: Option<IgnoreScope>,
    /// The codes of the mutators that are ignored, or `None` if every mutator is.
    mutators: Option<Vec<String>>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum IgnoreScope {
    /// The construct that follows the comment.
    Construct(Span),
    /// The 1-based line of the code that the comment trails.
    Line(u32),
}

impl IgnoreComments {
    /// Reads the comments of a program.
    ///
    /// `@mago-ignore mutate` excludes the construct that follows the comment, or the mutants on its line if it is at the
    /// end of a line of code.
    /// `@mago-ignore mutate:flip-boolean,remove-call` excludes only the mutants of the given mutators.
    pub(crate) fn new<'arena, A>(arena: &'arena A, source_file: &File, program: &Program<'arena>) -> Self
    where
        A: Arena,
    {
        let mut comments = Self::default();
        for (index, trivia) in program.trivia.iter().enumerate() {
            if !trivia.kind.is_comment() {
                continue;
            }

            let get_construct = || {
                let offset = get_next_token_offset(source_file, trivia, program.trivia.iter().skip(index + 1));

                find_construct(Node::Program(program), offset).map(IgnoreScope::Construct)
            };

            let annotations = get_pragmas(arena, source_file, trivia);
            if !annotations.is_empty() {
                comments.add(
                    annotations,
                    get_trailed_line(source_file, trivia.span).map(IgnoreScope::Line).or_else(get_construct),
                );
            }
        }

        comments
    }

    fn add(&mut self, annotations: Vec<Option<Vec<String>>>, scope: Option<IgnoreScope>) {
        for codes in annotations {
            let mutators = codes.filter(|codes| !codes.iter().any(|code| code == ALL));

            self.marks.push(IgnoreMark { scope, mutators });
        }
    }

    /// Determines whether a comment excludes a mutant that `mutator` makes from `node`, starting on `line`.
    pub(crate) fn exclude(&self, mutator: &str, node: Span, line: u32) -> bool {
        self.marks.iter().any(|mark| mark.matches(mutator, node, line))
    }
}

impl IgnoreMark {
    fn matches(&self, mutator: &str, node: Span, line: u32) -> bool {
        self.mutators.as_ref().is_none_or(|mutators| mutators.iter().any(|code| code == mutator))
            && match self.scope {
                Some(IgnoreScope::Construct(construct)) => construct.start <= node.start && node.end <= construct.end,
                Some(IgnoreScope::Line(marked)) => marked == line,
                None => false,
            }
    }
}

/// Returns the codes of each `@mago-ignore mutate` pragma of a comment, or `None` for a pragma that stands for every mutator.
fn get_pragmas<'arena, A>(arena: &'arena A, source_file: &File, trivia: &Trivia<'arena>) -> Vec<Option<Vec<String>>>
where
    A: Arena,
{
    if !contains(trivia.value, PRAGMA) {
        return Vec::new();
    }

    let mut annotations = Vec::new();
    for (offset, text) in comment_lines(trivia) {
        let Some(rest) = text
            .trim_ascii_start()
            .strip_prefix(PRAGMA.as_bytes())
            .and_then(|content| content.trim_ascii_start().strip_prefix(CATEGORY.as_bytes()))
        else {
            continue;
        };

        let codes = match rest.first() {
            Some(b':') => {
                let pragmas = Pragma::parse_comment(arena, source_file, trivia.span, [(offset, text)], CATEGORIES);

                Some(pragmas.iter().map(|pragma| pragma.code.to_string()).collect())
            }
            Some(byte) if !byte.is_ascii_whitespace() => continue,
            _ => None,
        };

        annotations.push(codes);
    }

    annotations
}

/// Returns the 1-based line of the code that a comment trails, or `None` if the comment does not end a line of code.
fn get_trailed_line(source_file: &File, comment: Span) -> Option<u32> {
    let contents = source_file.contents.as_ref();
    let range = comment.to_range_usize();
    let before = contents[..range.start].rsplit(|&byte| byte == b'\n').next().unwrap_or_default();
    let after = contents[range.end..].split(|&byte| byte == b'\n').next().unwrap_or_default();

    let trails_code = !before.trim_ascii().is_empty() && !before.trim_ascii().ends_with(b"<?php");

    (trails_code && after.trim_ascii().is_empty()).then(|| source_file.line_number(comment.start.offset) + 1)
}

fn get_next_token_offset<'ast, 'arena>(
    source_file: &File,
    comment: &Trivia<'arena>,
    following: impl Iterator<Item = &'ast Trivia<'arena>>,
) -> u32
where
    'arena: 'ast,
{
    let contents = source_file.contents.as_ref();
    let skip_whitespace = |offset: u32| {
        let rest = &contents[offset as usize..];

        offset + (rest.len() - rest.trim_ascii_start().len()) as u32
    };

    let mut offset = skip_whitespace(comment.span.end.offset);
    for trivia in following {
        if trivia.span.start.offset > offset {
            break;
        }

        offset = skip_whitespace(offset.max(trivia.span.end.offset));
    }

    offset
}

/// Returns the span of the outermost construct that starts at `offset`.
fn find_construct(root: Node<'_, '_>, offset: u32) -> Option<Span> {
    let mut parent = root;
    loop {
        let mut enclosing = None;
        parent.visit_children(|child| {
            if enclosing.is_none() && child.span().has_offset(offset) {
                enclosing = Some(child);
            }
        });

        let node = enclosing?;
        let span = node.span();
        if span.start.offset == offset && !matches!(node, Node::IfBody(_) | Node::IfStatementBody(_)) {
            return Some(span);
        }

        parent = node;
    }
}

fn contains(text: &[u8], needle: &str) -> bool {
    text.windows(needle.len()).any(|window| window == needle.as_bytes())
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use pretty_assertions::assert_eq;

    use crate::tests::generate_with;
    use crate::tests::registry_of;

    const CODE: &str = "swap-arithmetic-operator";
    const BOUNDARY: &str = "shift-comparison-boundary";

    /// Asserts the lines and the mutators of the mutants that remain, and the number of ignored mutants.
    fn assert_remaining(code: &str, expected: &[(u32, &str)], ignored: usize) {
        let result = generate_with(&registry_of(&[CODE, BOUNDARY]), "test.php", code);
        let remaining: Vec<(u32, &str)> = result.mutants.iter().map(|mutant| (mutant.line, mutant.mutator)).collect();

        assert_eq!(remaining, expected, "{code}");
        assert_eq!(result.ignored, ignored, "{code}");
        assert_eq!((result.dropped, result.dropped_by_semantics), (0, 0), "{code}");
    }

    #[test]
    fn pragma_ignores_the_following_declaration() {
        assert_remaining(
            indoc! {"
                <?php
                /**
                 * Adds.
                 *
                 * @mago-ignore mutate - because of rounding
                 */
                #[Pure]
                function add($a, $b) {
                    $c = fn() => $a - $b;
                    return $a + $b;
                }
                function sub($a, $b) { return $a - $b; }
            "},
            &[(12, CODE)],
            2,
        );
    }

    #[test]
    fn pragma_ignores_classes_and_members() {
        assert_remaining(
            indoc! {"
                <?php
                namespace App;
                /** @mago-ignore mutate */
                final class A {
                    public function a($a) { return $a + 1; }
                }
                class B {
                    /** @mago-ignore mutate */
                    public static function a($a) { return $a + 1; }
                    public function b($a) { return $a + 1; }
                }
            "},
            &[(10, CODE)],
            2,
        );
    }

    #[test]
    fn pragma_ignores_the_following_statement_or_expression() {
        assert_remaining(
            indoc! {"
                <?php
                // @mago-ignore mutate
                // More about this.
                if ($a > $b) {
                    $a + $b;
                }
                $x = $a + /* @mago-ignore mutate */ ($b - $c);
                $x = [
                    # @mago-ignore mutate
                    $a + $b,
                    $a - $b,
                ];
            "},
            &[(7, CODE), (11, CODE)],
            4,
        );
    }

    #[test]
    fn pragma_on_a_branch_does_not_ignore_the_other_branch() {
        assert_remaining(
            indoc! {"
                <?php
                if ($a > $b)
                    // @mago-ignore mutate
                    f($a + $b);
                else
                    f($a - $b);
            "},
            &[(2, BOUNDARY), (6, CODE)],
            1,
        );
    }

    #[test]
    fn pragma_without_a_following_construct_has_no_effect() {
        assert_remaining(
            "<?php\nfunction f($a) {\n    return $a + 1;\n    // @mago-ignore mutate\n}\n$a - 1;\n// @mago-ignore mutate\n",
            &[(3, CODE), (6, CODE)],
            0,
        );
    }

    #[test]
    fn pragma_after_the_opening_tag_ignores_only_the_first_statement() {
        assert_remaining("<?php /* @mago-ignore mutate */ $a + $b;\n$a - $b;\n", &[(2, CODE)], 1);
        assert_remaining("<?php // @mago-ignore mutate\n$a + $b;\n$a - $b;\n", &[(3, CODE)], 1);
    }

    #[test]
    fn pragma_ignores_the_following_construct() {
        assert_remaining(
            indoc! {"
                <?php
                // @mago-ignore mutate - the order has no effect
                function add($a, $b) {
                    return $a + $b;
                }
                /**
                 * @mago-ignore mutate
                 */
                $a
                    - $b;
                $a - $b;
            "},
            &[(11, CODE)],
            2,
        );
    }

    #[test]
    fn pragma_ignores_the_named_mutators() {
        assert_remaining(
            indoc! {"
                <?php
                // @mago-ignore mutate:swap-arithmetic-operator
                f($a + $b, $a > $b);
                // @mago-ignore mutate:swap-arithmetic-operator, shift-comparison-boundary because of rounding
                f($a + $b, $a > $b);
                // @mago-ignore mutate:all
                f($a + $b, $a > $b);
                // @mago-ignore mutate:Unknown
                f($a + $b);
            "},
            &[(3, BOUNDARY), (9, CODE)],
            5,
        );
    }

    #[test]
    fn pragma_at_the_end_of_a_line_ignores_that_line() {
        assert_remaining(
            indoc! {"
                <?php
                if ($a > $b) { // @mago-ignore mutate
                    $a + $b;
                    f($a + $b, $a > $b); // @mago-ignore mutate:swap-arithmetic-operator
                    $a + $b;
                }
            "},
            &[(3, CODE), (4, BOUNDARY), (5, CODE)],
            2,
        );
    }

    #[test]
    fn other_pragmas_do_not_ignore_mutants() {
        for pragma in [
            "@mago-ignore all",
            "@mago-ignore lint:all",
            "@mago-ignore mutated",
            "@mago-ignore mutates:swap-arithmetic-operator",
            "@mago-expect mutate",
            "@mago-expect mutate:swap-arithmetic-operator",
            "See @mago-ignore mutate",
        ] {
            assert_remaining(&format!("<?php\n// {pragma}\n$a + $b;\n"), &[(3, CODE)], 0);
        }
    }
}
