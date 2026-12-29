use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::facts::Kind;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::string::get_concatenation;
use crate::mutator::string::get_known_text;
use crate::mutator::string::get_left_neighbor;

#[derive(Debug, Clone, Copy)]
pub struct RemoveConcatOperand;

impl Mutator for RemoveConcatOperand {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-concat-operand",
            category: MutatorCategory::String,
            description: indoc! {"
                Removes one operand of `.`.

                A part of the string is missing. A test that passes does not check this part.

                In a chain such as `$a . $b . $c`, each operand gives one mutant. Two equal operands side by side give
                one mutant, because the string is the same without the one or the other. The mutator leaves out an empty
                string if the rest is certainly a string too.
            "},
            original_example: indoc! {"
                <?php

                function get_url(string $path): string
                {
                    return 'https://example.com/' . $path;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_url(string $path): string
                {
                    return $path;
                }
            "},
            needs_facts: true,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::Binary]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let Node::Binary(binary) = node else {
            return;
        };

        if !binary.operator.is_concatenation() {
            return;
        }

        let (lhs, rhs) = (binary.lhs.span(), binary.rhs.span());
        if get_concatenation(binary.lhs).is_none() && !is_empty_part(ctx, binary.lhs, binary.rhs) {
            ctx.propose_operator(lhs.to_end(rhs.start), b"");
        }

        let is_repeated = ctx.get_text(get_left_neighbor(binary).span()) == ctx.get_text(rhs);
        if !is_repeated && !is_empty_part(ctx, binary.rhs, binary.lhs) {
            ctx.propose_operator(rhs.from_start(lhs.end), b"");
        }
    }
}

/// Determines whether an operand is an empty string, and the value without it is the same string.
///
/// Without an operand such as `''`, the value of `$a . ''` is `$a`, which can have another type.
fn is_empty_part(ctx: &MutationContext<'_, '_>, operand: &Expression<'_>, rest: &Expression<'_>) -> bool {
    let is_in_concatenation =
        || matches!(ctx.get_parent(), Some(Node::Binary(parent)) if parent.operator.is_concatenation());
    let is_string = || {
        ctx.facts.get_type(rest.span()).is_some_and(|r#type| {
            !r#type.kinds().is_empty()
                && r#type.kinds().iter().all(|kind| matches!(kind, Kind::Text(_) | Kind::String { .. }))
        })
    };

    get_known_text(ctx, operand).is_some_and(|text| text.is_empty())
        && (is_in_concatenation()
            || get_concatenation(rest).is_some()
            || get_known_text(ctx, rest).is_some()
            || is_string())
}

#[cfg(test)]
mod tests {
    use crate::facts::Kind;
    use crate::tests::assert_mutants;
    use crate::tests::facts::facts;

    const CODE: &str = "remove-concat-operand";

    #[test]
    fn each_operand_of_a_chain_goes_away_once() {
        assert_mutants(CODE, "$a = $b . 'c';", &["$a = 'c';", "$a = $b;"]);
        assert_mutants(CODE, "$a = $b . '-' . $c;", &["$a = '-' . $c;", "$a = $b . $c;", "$a = $b . '-';"]);
    }

    #[test]
    fn two_equal_operands_side_by_side_give_one_mutant() {
        assert_mutants(CODE, "$a = $b . $b;", &["$a = $b;"]);
        assert_mutants(CODE, "$a = $b . $c . $c;", &["$a = $c . $c;", "$a = $b . $c;"]);
        assert_mutants(CODE, "$a = $b . $c . $b;", &["$a = $c . $b;", "$a = $b . $b;", "$a = $b . $c;"]);
    }

    #[test]
    fn an_empty_string_stays_only_if_the_rest_is_a_string() {
        assert_mutants(CODE, "$a = $b . '';", &["$a = '';", "$a = $b;"]);
        assert_mutants(CODE, "$a = $b . '' . $c;", &["$a = '' . $c;", "$a = $b . '';"]);
        facts().with_type("$b", &[Kind::ANY_STRING]).assert_mutants(CODE, "$a = $b . '';", &["$a = '';"]);
        facts().with_type("$b", &[Kind::ANY_STRING, Kind::Null]).assert_mutants(
            CODE,
            "$a = $b . '';",
            &["$a = '';", "$a = $b;"],
        );
    }

    #[test]
    fn the_rest_does_not_join_the_token_before_it() {
        assert_mutants(CODE, "return'a'.B;", &["return B;", "return'a';"]);
    }
}
