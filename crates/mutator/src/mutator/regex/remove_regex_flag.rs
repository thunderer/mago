use indoc::indoc;

use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::regex::pattern::Pattern;
use crate::mutator::regex::pattern::Syntax;
use crate::mutator::regex::pattern::TokenKind;
use crate::mutator::regex::pattern::get_patterns;

#[derive(Debug, Clone, Copy)]
pub struct RemoveRegexFlag;

impl Mutator for RemoveRegexFlag {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-regex-flag",
            category: MutatorCategory::Regex,
            description: indoc! {"
                Removes one flag, such as `i` or `u`, from a regular expression.

                A flag changes what the pattern matches. A test should have a string that matches only with the flag, or
                only without it.

                The mutator changes a pattern in any `preg_*` function, also in an array of patterns. It leaves out a
                flag that has no effect on the pattern: `S` and `X`, `i` without a letter, `s` without a dot, `m` and `D`
                without an anchor, and others.
            "},
            original_example: indoc! {"
                <?php

                function has_greeting(string $text): bool
                {
                    return preg_match('/hello/i', $text) === 1;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function has_greeting(string $text): bool
                {
                    return preg_match('/hello/', $text) === 1;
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

        for pattern in get_patterns(ctx, call) {
            let syntax = pattern.get_syntax();
            let flags = pattern.get_flags();
            for (index, &flag) in flags.iter().enumerate() {
                if flag.is_ascii_alphabetic()
                    && !flags[..index].contains(&flag)
                    && has_effect(&pattern, syntax.as_ref(), flag)
                {
                    pattern.propose_flag_removal(ctx, flag);
                }
            }
        }
    }
}

/// Determines whether a flag can change what the pattern matches.
///
/// PHP ignores `S`. `X` only makes an error of an unknown escape sequence, so it changes nothing in a valid pattern.
/// The effect of the other flags depends on the syntax of the pattern, if it is known.
fn has_effect(pattern: &Pattern, syntax: Option<&Syntax>, flag: u8) -> bool {
    if matches!(flag, b'S' | b'X') {
        return false;
    }

    let Some(syntax) = syntax else {
        return true;
    };

    let body = pattern.get_body();
    let has_kind = |kind: TokenKind| syntax.tokens.iter().any(|token| token.kind == kind);
    let has_text = |text: &[u8]| syntax.tokens.iter().any(|token| &body[token.range()] == text);

    match flag {
        b'A' => !is_anchored(pattern, syntax),
        b'D' => has_text(b"$") && !pattern.has_flag(b'm'),
        b'J' => has_repeated_name(syntax),
        b'U' => has_kind(TokenKind::Quantifier),
        b'i' => {
            syntax.tokens.iter().any(|token| token.kind == TokenKind::Element && depends_on_case(&body[token.range()]))
        }
        b'm' => has_text(b"^") || has_text(b"$"),
        b'n' => has_text(b"("),
        b'r' => pattern.has_flag(b'i') || has_kind(TokenKind::Options) || body.windows(2).any(|pair| pair == b"(?"),
        b's' => has_text(b"."),
        b'x' => body.iter().any(|byte| byte.is_ascii_whitespace() || matches!(byte, 0x0B | b'#')),
        _ => true,
    }
}

/// Determines whether each match starts at the start of the string because of an anchor in the pattern.
fn is_anchored(pattern: &Pattern, syntax: &Syntax) -> bool {
    let body = pattern.get_body();
    let starts: Vec<_> = (0..syntax.tokens.len()).filter(|index| syntax.is_first(*index)).collect();
    let bars = syntax.tokens.iter().filter(|token| token.kind == TokenKind::Bar && token.is_outside_groups()).count();

    starts.len() == bars + 1
        && starts.into_iter().all(|index| {
            let token = syntax.tokens[index];

            token.kind == TokenKind::Start && (!pattern.has_flag(b'm') || &body[token.range()] == br"\A")
        })
}

fn has_repeated_name(syntax: &Syntax) -> bool {
    let names = &syntax.names;

    names.iter().enumerate().any(|(index, name)| names[..index].contains(name))
}

/// Determines whether a character, an escape sequence, or a character class can match a letter in only one case.
fn depends_on_case(element: &[u8]) -> bool {
    let mut index = 0;
    while let Some(&byte) = element.get(index) {
        let next = element.get(index + 1).copied();
        let is_case_dependent = match byte {
            b'\\' => {
                index += 1;

                next.is_some_and(|next| {
                    next.is_ascii_digit() || matches!(next, b'N' | b'P' | b'c' | b'g' | b'k' | b'o' | b'p' | b'x')
                })
            }
            b'-' if index > 0 && next.is_some_and(|next| next != b']') => {
                !element[index - 1].is_ascii_digit() || !next.is_some_and(|next| next.is_ascii_digit())
            }
            byte => byte.is_ascii_alphabetic() || !byte.is_ascii(),
        };

        if is_case_dependent {
            return true;
        }

        index += 1;
    }

    false
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_patterns;

    const CODE: &str = "remove-regex-flag";

    #[test]
    fn each_flag_goes_away() {
        assert_patterns(CODE, "'/a.$/ims'", &["'/a.$/ms'", "'/a.$/is'", "'/a.$/im'"]);
        assert_patterns(CODE, "'/a/ii u'", &["'/a/ u'", "'/a/ii '"]);
    }

    #[test]
    fn each_delimiter_works() {
        for (opening, closing) in [("(", ")"), ("[", "]"), ("{", "}"), ("<", ">"), ("#", "#"), ("_", "_")] {
            assert_patterns(CODE, &format!("'{opening}a{closing}i'"), &[&format!("'{opening}a{closing}'")]);
        }

        assert_patterns(CODE, "'{a{2}}i'", &["'{a{2}}'"]);
    }

    #[test]
    fn a_pattern_with_an_unknown_flag_stays() {
        for pattern in ["'/a/ig'", "'/a/ie'", "'/a/i/'", "'aia'"] {
            assert_patterns(CODE, pattern, &[]);
        }
    }

    #[test]
    fn a_flag_needs_a_part_of_the_pattern_that_it_changes() {
        for (flag, with_effect, without_effect) in [
            ("A", "a", "^a"),
            ("D", "a$", r"a\$"),
            ("J", "(?<b>a)|(?<b>c)", "(?<b>a)|(?<c>c)"),
            ("U", "a+", r"a\+"),
            ("i", "[a]", r"\d[0-9]+-"),
            ("m", "^a", r"\Aa"),
            ("n", "(a)", "(?:a)"),
            ("s", "a.", r"a\.[.]"),
            ("x", "a b", "ab"),
            ("A", "^a|b", "^a|^b"),
            ("A", "^a|", r"\Aa"),
            ("i", "[!-~]", "[!~-]"),
            ("i", r"(1)\\1", "(1)"),
        ] {
            assert_patterns(CODE, &format!("'/{with_effect}/{flag}'"), &[&format!("'/{with_effect}/'")]);
            assert_patterns(CODE, &format!("'/{without_effect}/{flag}'"), &[]);
        }

        assert_patterns(CODE, "'/a$/mD'", &["'/a$/D'"]);
        assert_patterns(CODE, "'/a/r'", &[]);
        assert_patterns(CODE, "'/a/ir'", &["'/a/r'", "'/a/i'"]);
        assert_patterns(CODE, "'/a/SX'", &[]);
    }

    #[test]
    fn a_pattern_that_is_hard_to_read_loses_each_flag() {
        assert_patterns(CODE, r"'/\Q1\E/i'", &[r"'/\Q1\E/'"]);
    }
}
