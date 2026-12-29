use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::AssignmentOperator;
use mago_syntax::cst::BinaryOperator;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::facts::Kind;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::utils::is_one;
use crate::mutator::utils::is_one_or_minus_one;
use crate::mutator::utils::unwrap_parenthesized;

#[derive(Debug, Clone, Copy)]
pub struct SwapArithmeticOperator;

impl Mutator for SwapArithmeticOperator {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "swap-arithmetic-operator",
            category: MutatorCategory::Arithmetic,
            description: indoc! {"
                Replaces an arithmetic operator with another one, also in a compound assignment such as `+=`.

                `+` and `-` take the place of each other, and so do `*` and `/`. `%` and `**` become `*`, so an
                integer result stays an integer.

                The mutator leaves out `+` between arrays, because no other operator works on arrays. It also leaves
                out a right operand that gives the same result with both operators: `1` and `-1` for `*` and `/`, and
                `1` for `**`.
            "},
            original_example: indoc! {"
                <?php

                function get_net_price(float $price, float $discount): float
                {
                    return $price - $discount;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_net_price(float $price, float $discount): float
                {
                    return $price + $discount;
                }
            "},
            needs_facts: true,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::Binary, NodeKind::Assignment]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        match node {
            Node::Binary(binary) => {
                let replacement = match binary.operator {
                    BinaryOperator::Addition(span) if !is_array(ctx, binary.lhs) && !is_array(ctx, binary.rhs) => {
                        BinaryOperator::Subtraction(span)
                    }
                    BinaryOperator::Subtraction(span) => BinaryOperator::Addition(span),
                    BinaryOperator::Multiplication(span) if !is_one_or_minus_one(binary.rhs) => {
                        BinaryOperator::Division(span)
                    }
                    BinaryOperator::Division(span) if !is_one_or_minus_one(binary.rhs) => {
                        BinaryOperator::Multiplication(span)
                    }
                    BinaryOperator::Modulo(span) => BinaryOperator::Multiplication(span),
                    BinaryOperator::Exponentiation(span) if !is_one(unwrap_parenthesized(binary.rhs)) => {
                        BinaryOperator::Multiplication(span)
                    }
                    _ => return,
                };

                ctx.propose_binary_operator(binary, replacement);
            }
            Node::Assignment(assignment) => {
                let (span, replacement): (_, &[u8]) = match assignment.operator {
                    AssignmentOperator::Addition(span)
                        if !is_array(ctx, assignment.lhs) && !is_array(ctx, assignment.rhs) =>
                    {
                        (span, b"-=")
                    }
                    AssignmentOperator::Subtraction(span) => (span, b"+="),
                    AssignmentOperator::Multiplication(span) if !is_one_or_minus_one(assignment.rhs) => (span, b"/="),
                    AssignmentOperator::Division(span) if !is_one_or_minus_one(assignment.rhs) => (span, b"*="),
                    AssignmentOperator::Modulo(span) => (span, b"*="),
                    AssignmentOperator::Exponentiation(span) if !is_one(unwrap_parenthesized(assignment.rhs)) => {
                        (span, b"*=")
                    }
                    _ => return,
                };

                ctx.propose_operator(span, replacement);
            }
            _ => {}
        }
    }
}

/// Determines whether an expression is an array: it is written as one, or the facts give it no other type.
fn is_array(ctx: &MutationContext<'_, '_>, expression: &Expression<'_>) -> bool {
    if matches!(unwrap_parenthesized(expression), Expression::Array(_) | Expression::LegacyArray(_)) {
        return true;
    }

    ctx.facts.get_type(expression.span()).is_some_and(|r#type| {
        !r#type.kinds().is_empty() && r#type.kinds().iter().all(|kind| matches!(kind, Kind::Array { .. }))
    })
}

#[cfg(test)]
mod tests {
    use crate::facts::Kind;
    use crate::tests::assert_mutants;
    use crate::tests::facts::facts;

    const CODE: &str = "swap-arithmetic-operator";

    #[test]
    fn each_operator_has_one_replacement() {
        assert_mutants(CODE, "f($a + $b);", &["f($a - $b);"]);
        assert_mutants(CODE, "f($a - $b);", &["f($a + $b);"]);
        assert_mutants(CODE, "f($a * $b);", &["f($a / $b);"]);
        assert_mutants(CODE, "f($a / $b);", &["f($a * $b);"]);
        assert_mutants(CODE, "f($a % $b);", &["f($a * $b);"]);
        assert_mutants(CODE, "f($a ** $b);", &["f($a * $b);"]);
    }

    #[test]
    fn a_compound_assignment_changes_like_its_operator() {
        assert_mutants(CODE, "$a->b += $c;", &["$a->b -= $c;"]);
        assert_mutants(CODE, "$a->b -= $c;", &["$a->b += $c;"]);
        assert_mutants(CODE, "$a->b *= $c;", &["$a->b /= $c;"]);
        assert_mutants(CODE, "$a->b /= $c;", &["$a->b *= $c;"]);
        assert_mutants(CODE, "$a->b %= $c;", &["$a->b *= $c;"]);
        assert_mutants(CODE, "$a->b **= $c;", &["$a->b *= $c;"]);
        assert_mutants(CODE, "$a = $b; $a .= $b; $a ??= $b; $a |= $b;", &[]);
    }

    #[test]
    fn the_operands_keep_their_grouping() {
        assert_mutants(CODE, "$a = $b - $c * $d;", &["$a = $b + $c * $d;", "$a = $b - $c / $d;"]);
        assert_mutants(CODE, "$a = $b * $c + $d;", &["$a = $b / $c + $d;", "$a = $b * $c - $d;"]);
        assert_mutants(CODE, "$a = 2 ** $b ** $c;", &["$a = 2 * $b ** $c;", "$a = 2 ** ($b * $c);"]);
        assert_mutants(CODE, "$a = -$b ** $c;", &["$a = -($b * $c);"]);
        assert_mutants(CODE, "$a = $b ** $c % $d;", &["$a = $b * $c % $d;", "$a = $b ** $c * $d;"]);
    }

    #[test]
    fn the_new_operator_does_not_join_the_next_token() {
        assert_mutants(CODE, "$a = $b+-$c;", &["$a = $b- -$c;"]);
        assert_mutants(CODE, "$a = $b-+$c;", &["$a = $b+ +$c;"]);
        assert_mutants(CODE, "$a = $b**$c;", &["$a = $b*$c;"]);
    }

    #[test]
    fn a_sign_is_not_an_operation() {
        assert_mutants(CODE, "$a = -$b; $a = +$b;", &[]);
    }

    #[test]
    fn a_union_of_arrays_has_no_mutant() {
        assert_mutants(CODE, "$a = [1] + $b;", &[]);
        assert_mutants(CODE, "$a = $b + array(1);", &[]);
        assert_mutants(CODE, "$a += [1];", &[]);
        facts().with_type("$b", &[Kind::ANY_ARRAY]).assert_mutants(CODE, "$a = $b + $c;", &[]);
        facts().with_type("$a", &[Kind::ANY_ARRAY]).assert_mutants(CODE, "$a += $c;", &[]);
        facts().with_type("$b", &[Kind::ANY_ARRAY, Kind::ANY_INTEGER]).assert_mutants(
            CODE,
            "$a = $b + $c;",
            &["$a = $b - $c;"],
        );
    }

    #[test]
    fn a_right_operand_without_effect_has_no_mutant() {
        assert_mutants(CODE, "$a = $b * 1; $a = $b / 1; $a = $b * -1; $a = $b / -1.0; $a = $b ** 1;", &[]);
        assert_mutants(CODE, "$a *= 1; $a /= -1; $a **= (1);", &[]);
    }

    #[test]
    fn a_left_operand_of_one_has_an_effect() {
        assert_mutants(CODE, "$a = 1 * $b;", &["$a = 1 / $b;"]);
        assert_mutants(CODE, "$a = 1 / $b;", &["$a = 1 * $b;"]);
        assert_mutants(CODE, "$a = $b ** -1;", &["$a = $b * -1;"]);
        assert_mutants(CODE, "$a = $b % 1;", &["$a = $b * 1;"]);
    }
}
