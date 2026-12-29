use indoc::indoc;

use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::cst::BinaryOperator;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_syntax::cst::UnaryPrefixOperator;

use crate::context::MutationContext;
use crate::facts::Kind;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::comparison::is_condition_of;
use crate::mutator::utils::get_literal_value;
use crate::mutator::utils::unwrap_parenthesized;

#[derive(Debug, Clone, Copy)]
pub struct SwapSpaceshipOperands;

impl Mutator for SwapSpaceshipOperands {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "swap-spaceship-operands",
            category: MutatorCategory::Comparison,
            description: indoc! {"
                Swaps the operands of `<=>`, so that a sort gives the opposite order.

                The swap turns `1` into `-1`, and `-1` into `1`. The mutator leaves out a place where both numbers have the
                same effect: a condition, and a comparison with a literal such as `0` that is not `1` or `-1`.
            "},
            original_example: indoc! {"
                <?php

                function sort_by_price(array $products): array
                {
                    usort($products, fn(Product $a, Product $b): int => $a->price <=> $b->price);

                    return $products;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function sort_by_price(array $products): array
                {
                    usort($products, fn(Product $a, Product $b): int => $b->price <=> $a->price);

                    return $products;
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

        let get_operand = |operand| ctx.get_text(unwrap_parenthesized(operand).span());

        if matches!(binary.operator, BinaryOperator::Spaceship(_))
            && get_operand(binary.lhs) != get_operand(binary.rhs)
            && is_order_used(ctx, binary.span())
        {
            ctx.propose_swapped_operands(binary);
        }
    }
}

/// Determines whether the code around the current node, at `span`, can do different things for `1` and `-1`.
fn is_order_used(ctx: &MutationContext<'_, '_>, span: Span) -> bool {
    let Some(parent) = ctx.get_parent() else {
        return true;
    };

    match parent {
        Node::Binary(parent) => {
            let other = if unwrap_parenthesized(parent.lhs).span() == span { parent.rhs } else { parent.lhs };

            match parent.operator {
                BinaryOperator::Identical(_) | BinaryOperator::NotIdentical(_) => tells_order(other, true),
                BinaryOperator::Equal(_) | BinaryOperator::NotEqual(_) | BinaryOperator::AngledNotEqual(_) => {
                    tells_order(other, false)
                }
                BinaryOperator::And(_)
                | BinaryOperator::Or(_)
                | BinaryOperator::LowAnd(_)
                | BinaryOperator::LowOr(_)
                | BinaryOperator::LowXor(_) => false,
                _ => true,
            }
        }
        Node::UnaryPrefix(unary) => !matches!(
            unary.operator,
            UnaryPrefixOperator::Not(_) | UnaryPrefixOperator::BoolCast(..) | UnaryPrefixOperator::BooleanCast(..)
        ),
        Node::Conditional(conditional) => !is_condition_of(conditional, span),
        Node::If(_)
        | Node::IfStatementBodyElseIfClause(_)
        | Node::IfColonDelimitedBodyElseIfClause(_)
        | Node::While(_)
        | Node::DoWhile(_)
        | Node::For(_)
        | Node::ExpressionStatement(_) => false,
        _ => true,
    }
}

/// Determines whether an equality with `other` gives different results for `1` and `-1`.
fn tells_order(other: &Expression<'_>, is_strict: bool) -> bool {
    let Some(value) = get_literal_value(other) else {
        return true;
    };

    let is_equal_to =
        |number: i64| value == Kind::Integer(number, number) || (!is_strict && value.is_loosely_equal_to(number));

    is_equal_to(1) != is_equal_to(-1)
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "swap-spaceship-operands";

    #[test]
    fn the_operands_change_places() {
        assert_mutants(CODE, "return $a->age <=> $b->age;", &["return $b->age <=> $a->age;"]);
        assert_mutants(CODE, "return ($a ?? 0) <=> $b + 1;", &["return $b + 1 <=> ($a ?? 0);"]);
        assert_mutants(CODE, "return $a <=> $b ?: f();", &["return $b <=> $a ?: f();"]);
        assert_mutants(CODE, "return $a < $b; return $a == $b;", &[]);
    }

    #[test]
    fn equal_operands_have_no_mutant() {
        assert_mutants(CODE, "return $a <=> ($a);", &[]);
    }

    #[test]
    fn a_comparison_with_a_literal_needs_to_tell_the_order() {
        for literal in ["0", "2", "0.0", "'0'", "null", "false", "true"] {
            assert_mutants(CODE, &format!("return ($a <=> $b) == {literal};"), &[]);
            assert_mutants(CODE, &format!("return {literal} !== ($a <=> $b);"), &[]);
        }

        assert_mutants(CODE, "return ($a <=> $b) === 1;", &["return ($b <=> $a) === 1;"]);
        assert_mutants(CODE, "return ($a <=> $b) !== -1;", &["return ($b <=> $a) !== -1;"]);
        assert_mutants(CODE, "return ($a <=> $b) == '1';", &["return ($b <=> $a) == '1';"]);
        assert_mutants(CODE, "return ($a <=> $b) === '1';", &[]);
        assert_mutants(CODE, "return ($a <=> $b) > 0;", &["return ($b <=> $a) > 0;"]);
        assert_mutants(CODE, "return ($a <=> $b) === $c;", &["return ($b <=> $a) === $c;"]);
    }

    #[test]
    fn a_condition_does_not_tell_the_order() {
        for code in [
            "return !($a <=> $b);",
            "return (bool) ($a <=> $b);",
            "return $a <=> $b && $c;",
            "return ($a <=> $b) ? f() : g();",
            "if ($a <=> $b) { f(); }",
            "if ($c) { f(); } elseif ($a <=> $b) { g(); }",
            "while ($a <=> $b) { f(); }",
            "do { f(); } while ($a <=> $b);",
        ] {
            assert_mutants(CODE, code, &[]);
        }

        assert_mutants(CODE, "return -($a <=> $b);", &["return -($b <=> $a);"]);
        assert_mutants(CODE, "return $c ? $a <=> $b : 0;", &["return $c ? $b <=> $a : 0;"]);
    }
}
