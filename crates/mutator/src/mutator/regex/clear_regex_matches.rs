use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Access;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::utils::get_argument;
use crate::mutator::utils::unwrap_parenthesized;

#[derive(Debug, Clone, Copy)]
pub struct ClearRegexMatches;

impl Mutator for ClearRegexMatches {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "clear-regex-matches",
            category: MutatorCategory::Regex,
            description: indoc! {"
                Replaces a call of `preg_match()` that gives its matches with what the call does if nothing matches.

                The variable for the matches gets an empty array, and the result is `0`. The count of the empty array
                gives this `0`. A test that passes does not check the text that the pattern finds.

                The mutator leaves out `preg_match_all()`. Without a match, its array is not empty: it has one empty
                list for each group.
            "},
            original_example: indoc! {r"
                <?php

                function get_year(string $date): ?string
                {
                    preg_match('/\d{4}/', $date, $matches);

                    return $matches[0] ?? null;
                }
            "},
            mutated_example: indoc! {r"
                <?php

                function get_year(string $date): ?string
                {
                    \count($matches = []);

                    return $matches[0] ?? null;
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

        if ctx.is_function_named(call.function, &["preg_match"])
            && let Some(matches) = get_argument(&call.argument_list, 2, "matches")
            && takes_value(matches)
        {
            let text = [b"\\count(".as_slice(), ctx.get_text(matches.span()), b" = [])"].concat();

            ctx.propose_operator(call.span(), &text);
        }
    }
}

/// Determines whether an expression can be the target of an assignment.
fn takes_value(expression: &Expression<'_>) -> bool {
    matches!(
        unwrap_parenthesized(expression),
        Expression::Variable(_)
            | Expression::ArrayAccess(_)
            | Expression::ArrayAppend(_)
            | Expression::Access(Access::Property(_) | Access::StaticProperty(_))
    )
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "clear-regex-matches";

    #[test]
    fn the_matches_get_an_empty_array_and_the_result_is_zero() {
        assert_mutants(CODE, "preg_match($a, $b, $c);", &["\\count($c = []);"]);
        assert_mutants(CODE, "if (!preg_match($a, $b, $c->d[1], 0, 2)) {}", &["if (!\\count($c->d[1] = [])) {}"]);
        assert_mutants(
            CODE,
            "return preg_match($a, $b, matches: A::$c) === 1;",
            &["return \\count(A::$c = []) === 1;"],
        );
    }

    #[test]
    fn a_call_without_a_variable_for_the_matches_has_no_mutant() {
        assert_mutants(CODE, "preg_match($a, $b); preg_match($a, $b, ...$c); preg_match($a, $b, f());", &[]);
        assert_mutants(CODE, "preg_match_all($a, $b, $c); preg_match(...);", &[]);
    }
}
