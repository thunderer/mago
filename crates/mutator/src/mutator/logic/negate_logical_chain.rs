use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_text_edit::TextEdit;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::logic::get_chain;
use crate::mutator::logic::get_effective_operands;
use crate::mutator::logic::get_negated_operand;
use crate::mutator::logic::is_negated_by_parent;
use crate::mutator::logic::is_value_unused;
use crate::mutator::utils::get_boolean;
use crate::mutator::utils::unwrap_parenthesized;

#[derive(Debug, Clone, Copy)]
pub struct NegateLogicalChain;

impl Mutator for NegateLogicalChain {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "negate-logical-chain",
            category: MutatorCategory::Logic,
            description: indoc! {"
                Negates a chain of `&&` or `||`, also if the chain has `and` or `or`. One mutant negates the result of
                the chain, and another one negates every operand.

                The two mutants are different: `!($a && $b)` is true if one operand is false, and `!$a && !$b` is true
                only if both are false. A test that passes with the first one does not check the result at all.

                The mutator does not negate the result after `!`, or in the condition of a ternary with two values. This
                does the same as the code without the `!`, or as the ternary with its values swapped. It also does not
                negate a result that no code uses. It does not negate every operand if the value of only one operand has an
                effect.
            "},
            original_example: indoc! {"
                <?php

                function is_valid_name(string $name, bool $is_taken): bool
                {
                    return $name !== '' && !$is_taken;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function is_valid_name(string $name, bool $is_taken): bool
                {
                    return !($name !== '' && !$is_taken);
                }
            "},
            needs_facts: false,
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

        if get_chain(ctx, binary).is_none() {
            return;
        }

        let span = binary.span();
        if !is_negated_by_parent(ctx, span) && !is_value_unused(ctx, span) {
            let text = [b"!(".as_slice(), ctx.get_text(span), b")"].concat();

            ctx.propose_operator(span, &text);
        }

        let operands = get_effective_operands(ctx, binary).unwrap_or_default();
        if operands.len() > 1 {
            let edits = operands.into_iter().map(|operand| negate(ctx, operand)).collect();

            ctx.propose_edits(edits);
        }
    }
}

/// Creates an edit that negates an operand, without a second `!` in front of it.
fn negate<'arena>(ctx: &MutationContext<'_, 'arena>, operand: &Expression<'arena>) -> TextEdit {
    let inner = unwrap_parenthesized(operand);
    if let Some(value) = get_boolean(inner) {
        return ctx.replace_token(inner.span(), if value { b"false" } else { b"true" });
    }

    match inner {
        Expression::UnaryPrefix(unary) if unary.operator.is_not() => {
            ctx.replace_token(unary.span(), ctx.get_text(unary.operand.span()))
        }
        _ => ctx.replace_token(operand.span(), &get_negated_operand(ctx, operand)),
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "negate-logical-chain";

    #[test]
    fn a_chain_has_a_mutant_for_its_result_and_one_for_all_operands() {
        assert_mutants(CODE, "return $a && $b && $c;", &["return !$a && !$b && !$c;", "return !($a && $b && $c);"]);
        assert_mutants(CODE, "return $a or $b;", &["return !$a or !$b;", "return !($a or $b);"]);
    }

    #[test]
    fn a_negated_operand_loses_its_negation() {
        assert_mutants(
            CODE,
            "return !$a || $b > 1 || (true);",
            &["return !(!$a || $b > 1 || (true));", "return $a || !($b > 1) || (false);"],
        );
        assert_mutants(CODE, "return $a and!f();", &["return !$a and f();", "return !($a and!f());"]);
    }

    #[test]
    fn a_chain_of_the_other_operation_is_a_chain_of_its_own() {
        assert_mutants(
            CODE,
            "return $a && ($b || $c);",
            &[
                "return !$a && !($b || $c);",
                "return !($a && ($b || $c));",
                "return $a && (!$b || !$c);",
                "return $a && (!($b || $c));",
            ],
        );
    }

    #[test]
    fn the_condition_of_a_ternary_with_two_values_keeps_its_result() {
        assert_mutants(CODE, "return $a && $b ? 1 : 2;", &["return !$a && !$b ? 1 : 2;"]);
        assert_mutants(CODE, "return $a && $b ?: 2;", &["return !$a && !$b ?: 2;", "return !($a && $b) ?: 2;"]);
        assert_mutants(
            CODE,
            "return $c ? $a : ($a && $b);",
            &["return $c ? $a : (!$a && !$b);", "return $c ? $a : (!($a && $b));"],
        );
    }

    #[test]
    fn a_chain_after_a_negation_keeps_it() {
        assert_mutants(CODE, "return !($a && $b);", &["return !(!$a && !$b);"]);
    }

    #[test]
    fn a_value_without_effect_does_not_change() {
        assert_mutants(CODE, "$a && f();", &[]);
        assert_mutants(CODE, "$a && $b && f();", &["!$a && !$b && f();"]);
        assert_mutants(CODE, "return $a || throw $b;", &["return !($a || throw $b);"]);
    }

    #[test]
    fn xor_is_not_a_chain() {
        assert_mutants(CODE, "return $a xor $b;", &[]);
    }
}
