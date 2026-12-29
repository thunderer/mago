use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::BinaryOperator;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::comparison::is_negated_by_parent;

#[derive(Debug, Clone, Copy)]
pub struct NegateComparison;

impl Mutator for NegateComparison {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "negate-comparison",
            category: MutatorCategory::Comparison,
            description: indoc! {"
                Replaces a comparison operator with its opposite: `==` with `!=`, `===` with `!==`, `<` with `>=`, `>` with
                `<=`, and each of them the other way round. `<>` is the same operator as `!=`.

                A test that passes with the opposite result does not check the comparison at all. `<=>` has no opposite,
                because its result is a number.

                The mutator leaves out a comparison after `!`, and the condition of a ternary with two values. The
                opposite does the same there as the code without the `!`, or as the ternary with its values swapped.
            "},
            original_example: indoc! {"
                <?php

                function can_vote(int $age): bool
                {
                    return $age >= 18;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function can_vote(int $age): bool
                {
                    return $age < 18;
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

        let replacement = match binary.operator {
            BinaryOperator::Equal(span) => BinaryOperator::NotEqual(span),
            BinaryOperator::NotEqual(span) | BinaryOperator::AngledNotEqual(span) => BinaryOperator::Equal(span),
            BinaryOperator::Identical(span) => BinaryOperator::NotIdentical(span),
            BinaryOperator::NotIdentical(span) => BinaryOperator::Identical(span),
            BinaryOperator::LessThan(span) => BinaryOperator::GreaterThanOrEqual(span),
            BinaryOperator::GreaterThanOrEqual(span) => BinaryOperator::LessThan(span),
            BinaryOperator::GreaterThan(span) => BinaryOperator::LessThanOrEqual(span),
            BinaryOperator::LessThanOrEqual(span) => BinaryOperator::GreaterThan(span),
            _ => return,
        };

        if !is_negated_by_parent(ctx, binary.span()) {
            ctx.propose_binary_operator(binary, replacement);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "negate-comparison";

    #[test]
    fn each_operator_becomes_its_opposite() {
        for (operator, opposite) in [
            ("==", "!="),
            ("!=", "=="),
            ("<>", "=="),
            ("===", "!=="),
            ("!==", "==="),
            ("<", ">="),
            (">=", "<"),
            (">", "<="),
            ("<=", ">"),
        ] {
            assert_mutants(CODE, &format!("return $left {operator} f();"), &[&format!("return $left {opposite} f();")]);
        }
    }

    #[test]
    fn an_operator_without_a_boolean_opposite_has_no_mutant() {
        assert_mutants(CODE, "return [$a <=> $b, $a instanceof B, $a && $b, $a ?? $b];", &[]);
    }

    #[test]
    fn a_comparison_after_a_not_has_no_mutant() {
        assert_mutants(CODE, "return !($a < $b);", &[]);
        assert_mutants(CODE, "return !(($a < $b) && $c);", &["return !(($a >= $b) && $c);"]);
    }

    #[test]
    fn the_condition_of_a_ternary_has_no_mutant() {
        assert_mutants(CODE, "return ($a < $b) ? f() : g();", &[]);
        assert_mutants(CODE, "return $a < $b ?: g();", &["return $a >= $b ?: g();"]);
        assert_mutants(
            CODE,
            "return $a ? $b == 1 : $b < 2;",
            &["return $a ? $b != 1 : $b < 2;", "return $a ? $b == 1 : $b >= 2;"],
        );
    }
}
