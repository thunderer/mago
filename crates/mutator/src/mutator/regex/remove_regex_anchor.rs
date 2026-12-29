use indoc::indoc;

use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::regex::pattern::LIMIT;
use crate::mutator::regex::pattern::Pattern;
use crate::mutator::regex::pattern::Syntax;
use crate::mutator::regex::pattern::TokenKind;
use crate::mutator::regex::pattern::get_patterns;
use crate::mutator::regex::pattern::is_test;

#[derive(Debug, Clone, Copy)]
pub struct RemoveRegexAnchor;

impl Mutator for RemoveRegexAnchor {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-regex-anchor",
            category: MutatorCategory::Regex,
            description: indoc! {"
                Removes an anchor from a regular expression: `^` or `\\A` for the start, and `$`, `\\Z`, or `\\z` for the
                end.

                Without the anchor, the pattern also matches a string with other text before or after the match. A test
                should have such a string.

                The mutator changes a pattern in any `preg_*` function, also in an array of patterns. It leaves out `^`
                and `$` that are plain characters, as in `[$]` or `\\^`. It also leaves out an anchor that has no effect
                on a call that only tests a string, as in `/^.*a/s`. It makes at most five mutants of one pattern.
            "},
            original_example: indoc! {r"
                <?php

                function is_number(string $text): bool
                {
                    return preg_match('/^\d+/', $text) === 1;
                }
            "},
            mutated_example: indoc! {r"
                <?php

                function is_number(string $text): bool
                {
                    return preg_match('/\d+/', $text) === 1;
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::FunctionCall]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let Node::FunctionCall(call) = node else {
            return;
        };

        let is_test = is_test(ctx, call);
        for pattern in get_patterns(ctx, call) {
            let Some(syntax) = pattern.get_syntax() else {
                continue;
            };

            let anchors = syntax.tokens.iter().enumerate().filter(|(index, token)| {
                matches!(token.kind, TokenKind::Start | TokenKind::End)
                    && !(is_test && is_redundant(&pattern, &syntax, *index))
            });

            for (_, anchor) in anchors.take(LIMIT) {
                pattern.propose_part_removal(ctx, &syntax, &anchor.range());
            }
        }
    }
}

/// Determines whether the pattern has a match in the same strings without the anchor at `index`.
///
/// This is certain for a pattern that is only an anchor, for `^` with the flag `A`, and for an anchor beside `.*` with
/// the flag `s`, which reaches both ends of a string.
fn is_redundant(pattern: &Pattern, syntax: &Syntax, index: usize) -> bool {
    if syntax.tokens.len() == 1 {
        return true;
    }

    let body = pattern.get_body();
    let is_text = |index: Option<usize>, texts: &[&[u8]]| {
        index.is_some_and(|index| texts.contains(&&body[syntax.tokens[index].range()]))
    };
    let is_any_text = |dot: Option<usize>, quantifier: Option<usize>| {
        pattern.has_flag(b's') && is_text(dot, &[b"."]) && is_text(quantifier, &[b"*", b"*?"])
    };

    if syntax.tokens[index].kind == TokenKind::Start {
        let next = syntax.get_next(index);

        syntax.is_first(index)
            && (pattern.has_flag(b'A') || is_any_text(next, next.and_then(|next| syntax.get_next(next))))
    } else {
        let previous = syntax.get_previous(index);

        syntax.is_last(index) && is_any_text(previous.and_then(|previous| syntax.get_previous(previous)), previous)
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;
    use crate::tests::assert_patterns;

    const CODE: &str = "remove-regex-anchor";

    #[test]
    fn each_anchor_goes_away() {
        assert_patterns(CODE, "'/^ab$/'", &["'/ab$/'", "'/^ab/'"]);
        assert_patterns(CODE, r"'/\Aab\z/'", &[r"'/ab\z/'", r"'/\Aab/'"]);
        assert_patterns(CODE, "'/^a|(?:b|c$)/'", &["'/a|(?:b|c$)/'", "'/^a|(?:b|c)/'"]);
    }

    #[test]
    fn a_plain_character_stays() {
        assert_patterns(CODE, r"'/\^a\$[$][^b]\\\\\$/'", &[]);
        assert_patterns(CODE, r"'/a\\\\$/'", &[r"'/a\\\\/'"]);
        assert_patterns(CODE, "'/a # ^b\n/x'", &[]);
    }

    #[test]
    fn each_form_of_a_pattern_works() {
        assert_patterns(CODE, "'{^a{2}}i'", &["'{a{2}}i'"]);
        assert_patterns(CODE, "' (^(a))'", &["' ((a))'"]);
        assert_patterns(CODE, "'_^a_'", &["'_a_'"]);
        assert_patterns(CODE, r#""~^\\d\n\$~""#, &[r#""~\\d\n\$~""#, r#""~^\\d\n~""#]);
        assert_patterns(CODE, "b'/^a/'", &["b'/a/'"]);
    }

    #[test]
    fn a_condition_and_a_call_of_a_group_are_parts_of_a_pattern() {
        assert_patterns(
            CODE,
            "'/(?(DEFINE)(?<n>a))^(?&n)$/'",
            &["'/(?(DEFINE)(?<n>a))(?&n)$/'", "'/(?(DEFINE)(?<n>a))^(?&n)/'"],
        );
        assert_patterns(
            CODE,
            "'/^(a)(?(1)b|c)(?1)(?R)?$/'",
            &["'/(a)(?(1)b|c)(?1)(?R)?$/'", "'/^(a)(?(1)b|c)(?1)(?R)?/'"],
        );
    }

    #[test]
    fn a_string_that_is_not_a_readable_pattern_stays() {
        for pattern in ["'^a'", "'a^a'", "'/^a'", "'/^a/k'", "''", r"'/\Q^\E/'", "'/^a(?(?=b)c)/'", "'/^(a/'", "$c"] {
            assert_patterns(CODE, pattern, &[]);
        }
    }

    #[test]
    fn an_anchor_between_parts_that_would_join_stays() {
        assert_patterns(CODE, r"'/(a)\1$2/'", &[]);
        assert_patterns(CODE, r#""/\x4$1/""#, &[]);
    }

    #[test]
    fn every_function_with_a_pattern_has_mutants() {
        for function in [
            "preg_filter",
            "preg_grep",
            "preg_match",
            "preg_match_all",
            "preg_replace",
            "preg_replace_callback",
            "preg_split",
        ] {
            assert_mutants(CODE, &format!("$a = {function}('/^b/', $c);"), &[&format!("$a = {function}('/b/', $c);")]);
        }

        assert_mutants(CODE, "$a = preg_quote('/^b/'); $a = f('/^b/', $c); $a = $b->preg_match('/^b/', $c);", &[]);
    }

    #[test]
    fn each_pattern_of_an_array_has_mutants() {
        assert_mutants(
            CODE,
            "$a = preg_replace(['/^b/', $c, 1 => '/d$/'], '', $e);",
            &[
                "$a = preg_replace(['/b/', $c, 1 => '/d$/'], '', $e);",
                "$a = preg_replace(['/^b/', $c, 1 => '/d/'], '', $e);",
            ],
        );
        assert_mutants(
            CODE,
            "$a = preg_replace_callback_array(['/^b/' => '/^c/'], $d);",
            &["$a = preg_replace_callback_array(['/b/' => '/^c/'], $d);"],
        );
    }

    #[test]
    fn an_anchor_without_effect_on_a_test_stays() {
        for pattern in ["/^/", "/^.*a/s", "/a.*$/s", "/^a/A"] {
            assert_mutants(CODE, &format!("$a = preg_match('{pattern}', $b);"), &[]);
        }

        assert_mutants(CODE, "$a = preg_match('/^.*a/', $b);", &["$a = preg_match('/.*a/', $b);"]);
        assert_mutants(
            CODE,
            "$a = preg_match('/^.*a/s', $b, $c, 0, 1);",
            &["$a = preg_match('/.*a/s', $b, $c, 0, 1);"],
        );
        assert_mutants(CODE, "$a = preg_match('/b(^.*a)/s', $b);", &["$a = preg_match('/b(.*a)/s', $b);"]);
    }
}
