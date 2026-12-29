use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::BinaryOperator;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::logic::LogicalOperation;
use crate::mutator::logic::get_effective_operands;
use crate::mutator::logic::get_negated_operand;
use crate::mutator::utils::get_boolean;
use crate::mutator::utils::unwrap_parenthesized;

#[derive(Debug, Clone, Copy)]
pub struct NegateLogicalOperand;

impl Mutator for NegateLogicalOperand {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "negate-logical-operand",
            category: MutatorCategory::Logic,
            description: indoc! {"
                Negates one operand of a chain of `&&` or `||`, also if the chain has `and` or `or`. Each operand gives
                one mutant.

                A test that passes with the negated operand does not check that this operand has an effect on the result.

                The mutator leaves out an operand that another mutator negates: a comparison, an `instanceof` check, an
                operand that starts with `!`, `true`, `false`, and a chain inside the chain. It also leaves out an
                operand whose value has no effect, such as `exit`, or the last operand of a chain that is a statement.
            "},
            original_example: indoc! {"
                <?php

                function can_publish(bool $is_reviewed, bool $is_admin): bool
                {
                    return $is_reviewed || $is_admin;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function can_publish(bool $is_reviewed, bool $is_admin): bool
                {
                    return !$is_reviewed || $is_admin;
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

        for operand in get_effective_operands(ctx, binary).unwrap_or_default() {
            if !has_other_negation(operand) {
                let text = get_negated_operand(ctx, operand);

                ctx.propose_operator(operand.span(), &text);
            }
        }
    }
}

/// Determines whether a mutant of another mutator negates the operand.
fn has_other_negation(operand: &Expression<'_>) -> bool {
    if LogicalOperation::of_expression(operand).is_some() {
        return true;
    }

    match unwrap_parenthesized(operand) {
        Expression::Binary(binary) => {
            binary.operator.is_instanceof()
                || (binary.operator.is_comparison() && !matches!(binary.operator, BinaryOperator::Spaceship(_)))
        }
        Expression::UnaryPrefix(unary) => unary.operator.is_not(),
        operand => get_boolean(operand).is_some(),
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "negate-logical-operand";

    #[test]
    fn each_operand_of_a_chain_has_one_mutant() {
        assert_mutants(
            CODE,
            "return $a && f() && $b->c;",
            &["return !$a && f() && $b->c;", "return $a && !f() && $b->c;", "return $a && f() && !$b->c;"],
        );
        assert_mutants(
            CODE,
            "return $a || ($b or $c);",
            &["return !$a || ($b or $c);", "return $a || (!$b or $c);", "return $a || ($b or !$c);"],
        );
    }

    #[test]
    fn the_negation_applies_to_the_whole_operand() {
        assert_mutants(
            CODE,
            "return $a % 2 || ($b ?? $c);",
            &["return !($a % 2) || ($b ?? $c);", "return $a % 2 || !($b ?? $c);"],
        );
        assert_mutants(CODE, "return $a > 1 && $b = f();", &["return $a > 1 && !($b = f());"]);
        assert_mutants(CODE, "return isset($a) and$b;", &["return !isset($a) and$b;", "return isset($a) and!$b;"]);
    }

    #[test]
    fn an_operand_that_another_mutator_negates_has_no_mutant() {
        assert_mutants(CODE, "return $a === 1 && $b < 2 && $c instanceof A && !$d && true;", &[]);
        assert_mutants(CODE, "return ($a != 1) || (!$b);", &[]);
        assert_mutants(CODE, "return ($a <=> 1) || $b >= 1;", &["return !($a <=> 1) || $b >= 1;"]);
        assert_mutants(CODE, "return ($a xor $b) || $c > 1;", &["return !($a xor $b) || $c > 1;"]);
    }

    #[test]
    fn a_chain_inside_a_chain_changes_only_in_its_operands() {
        assert_mutants(
            CODE,
            "return $a && ($b || $c > 1);",
            &["return !$a && ($b || $c > 1);", "return $a && (!$b || $c > 1);"],
        );
    }

    #[test]
    fn an_operand_whose_value_has_no_effect_has_no_mutant() {
        assert_mutants(CODE, "$a && f();", &["!$a && f();"]);
        assert_mutants(CODE, "$a || ($b && f());", &["!$a || ($b && f());", "$a || (!$b && f());"]);
        assert_mutants(CODE, "($a && $b) || f();", &["(!$a && $b) || f();", "($a && !$b) || f();"]);
        assert_mutants(CODE, "return $a || throw $b;", &["return !$a || throw $b;"]);
        assert_mutants(CODE, "return $a or exit(1);", &["return !$a or exit(1);"]);
    }
}
