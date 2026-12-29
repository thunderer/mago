use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::AssignmentOperator;
use mago_syntax::cst::Binary;
use mago_syntax::cst::BinaryOperator;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Literal;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_syntax::cst::Statement;
use mago_syntax::cst::Variable;

use crate::context::MutationContext;
use crate::facts::Kind;
use crate::facts::Type;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::comparison::get_type;
use crate::mutator::comparison::is_condition_of;
use crate::mutator::utils::unwrap_parenthesized;

#[derive(Debug, Clone, Copy)]
pub struct ShiftComparisonBoundary;

impl Mutator for ShiftComparisonBoundary {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "shift-comparison-boundary",
            category: MutatorCategory::Comparison,
            description: indoc! {"
                Moves the limit of a comparison: `>` and `>=` take the place of each other, and so do `<` and `<=`.

                The result changes only if both operands are equal, so a test should use the limit itself.

                The mutator leaves out a comparison if the types from the analyzer show that this has no effect. The
                operands are numbers that are never equal, such as an integer and `0.5`. Or the code only takes the smaller
                or the larger one of two integers, as `$a > $b ? $a : $b` does, and equal integers are the same value.
            "},
            original_example: indoc! {"
                <?php

                function has_free_shipping(int $total): bool
                {
                    return $total >= 100;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function has_free_shipping(int $total): bool
                {
                    return $total > 100;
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

        let replacement = match binary.operator {
            BinaryOperator::GreaterThan(span) => BinaryOperator::GreaterThanOrEqual(span),
            BinaryOperator::GreaterThanOrEqual(span) => BinaryOperator::GreaterThan(span),
            BinaryOperator::LessThan(span) => BinaryOperator::LessThanOrEqual(span),
            BinaryOperator::LessThanOrEqual(span) => BinaryOperator::LessThan(span),
            _ => return,
        };

        if let (Some(left), Some(right)) = (get_type(ctx, binary.lhs), get_type(ctx, binary.rhs))
            && (!can_be_equal(&left, &right) || (is_integer(&left) && is_integer(&right) && picks_operand(ctx, binary)))
        {
            return;
        }

        ctx.propose_binary_operator(binary, replacement);
    }
}

/// Determines whether two values, one of each type, can be equal. The answer is no only for numbers.
fn can_be_equal(left: &Type, right: &Type) -> bool {
    left.kinds().iter().any(|left| {
        right.kinds().iter().any(|right| match (*left, *right) {
            (Kind::Integer(from, to), Kind::Integer(first, last)) => from <= last && first <= to,
            (Kind::Integer(from, to), Kind::Float(Some(value)))
            | (Kind::Float(Some(value)), Kind::Integer(from, to)) => {
                value.fract() == 0.0 && from as f64 <= value && value <= to as f64
            }
            _ => true,
        })
    })
}

fn is_integer(r#type: &Type) -> bool {
    r#type.kinds().iter().all(|kind| matches!(kind, Kind::Integer(..)))
}

/// Determines whether the comparison only decides which one of its operands the code uses.
///
/// This is `$a > $b ? $a : $b`, or `if ($a > $b) { $b = $a; }`, with any of the operators and in both orders.
fn picks_operand(ctx: &MutationContext<'_, '_>, binary: &Binary<'_>) -> bool {
    let values = match ctx.get_parent() {
        Some(Node::Conditional(conditional)) if is_condition_of(conditional, binary.span()) => {
            conditional.then.map(|then| (then, conditional.r#else))
        }
        Some(Node::If(r#if)) if !r#if.body.has_else_clause() && !r#if.body.has_else_if_clauses() => {
            get_only_assignment(r#if.body.statements())
        }
        _ => None,
    };

    values.is_some_and(|(first, second)| {
        let is_same = |operand, value| is_same_operand(ctx, operand, value);

        (is_same(binary.lhs, first) && is_same(binary.rhs, second))
            || (is_same(binary.lhs, second) && is_same(binary.rhs, first))
    })
}

/// Returns the target and the value of an assignment, if it is all that the statements do.
fn get_only_assignment<'arena>(
    statements: &[Statement<'arena>],
) -> Option<(&'arena Expression<'arena>, &'arena Expression<'arena>)> {
    match statements {
        [Statement::Block(block)] => get_only_assignment(block.statements.as_slice()),
        [Statement::Expression(statement)] => match statement.expression {
            Expression::Assignment(assignment) if matches!(assignment.operator, AssignmentOperator::Assign(_)) => {
                Some((assignment.lhs, assignment.rhs))
            }
            _ => None,
        },
        _ => None,
    }
}

/// Determines whether two expressions are the same variable or the same integer.
fn is_same_operand(ctx: &MutationContext<'_, '_>, operand: &Expression<'_>, value: &Expression<'_>) -> bool {
    let (operand, value) = (unwrap_parenthesized(operand), unwrap_parenthesized(value));

    matches!(operand, Expression::Variable(Variable::Direct(_)) | Expression::Literal(Literal::Integer(_)))
        && ctx.get_text(operand.span()) == ctx.get_text(value.span())
}

#[cfg(test)]
mod tests {
    use crate::facts::Kind;
    use crate::tests::assert_mutants;
    use crate::tests::facts::facts;

    const ANY_FLOAT: Kind = Kind::Float(None);
    const CODE: &str = "shift-comparison-boundary";

    #[test]
    fn each_operator_gains_or_loses_the_limit() {
        assert_mutants(CODE, "return $size > $max;", &["return $size >= $max;"]);
        assert_mutants(CODE, "return $size >= $max;", &["return $size > $max;"]);
        assert_mutants(CODE, "return $size < $max;", &["return $size <= $max;"]);
        assert_mutants(CODE, "return $size <= $max;", &["return $size < $max;"]);
        assert_mutants(CODE, "return [$a == $b, $a !== $b, $a <=> $b, $a << $b];", &[]);
    }

    #[test]
    fn numbers_that_are_never_equal_have_no_mutant() {
        let place = || facts().with_type("$place", &[Kind::Integer(1, 500)]);

        place().assert_mutants(CODE, "return $place > 0;", &[]);
        place().assert_mutants(CODE, "return $place > 1;", &["return $place >= 1;"]);
        place().assert_mutants(CODE, "return 500 < $place;", &["return 500 <= $place;"]);
        place().assert_mutants(CODE, "return 501 < $place;", &[]);
        place().assert_mutants(CODE, "return $place >= 1.5;", &[]);
        place().assert_mutants(CODE, "return $place >= 2.0;", &["return $place > 2.0;"]);
    }

    #[test]
    fn one_kind_that_can_be_equal_is_enough() {
        facts().with_type("$rate", &[Kind::Integer(1, 9), ANY_FLOAT]).assert_mutants(
            CODE,
            "return $rate > 0;",
            &["return $rate >= 0;"],
        );
        facts().with_type("$rate", &[Kind::Integer(1, 9), Kind::Null]).assert_mutants(
            CODE,
            "return $rate > 0;",
            &["return $rate >= 0;"],
        );
    }

    #[test]
    fn the_choice_between_two_integers_has_no_mutant() {
        let integers = || facts().with_type("$a", &[Kind::ANY_INTEGER]).with_type("$b", &[Kind::ANY_INTEGER]);

        for code in [
            "return $a > $b ? $a : $b;",
            "return ($a <= $b) ? ($b) : $a;",
            "return $a < 0 ? 0 : $a;",
            "if ($a > $b) { $b = $a; }",
            "if ($a >= $b) $a = $b;",
            "if ($a < $b): $a = $b; endif;",
        ] {
            integers().assert_mutants(CODE, code, &[]);
        }
    }

    #[test]
    fn a_choice_that_equal_operands_change_has_a_mutant() {
        let integers = || facts().with_type("$a", &[Kind::ANY_INTEGER]).with_type("$b", &[Kind::ANY_INTEGER]);

        for (code, mutant) in [
            ("return $a > $b ? $a : $c;", "return $a >= $b ? $a : $c;"),
            ("return $c ? $a > $b : $b;", "return $c ? $a >= $b : $b;"),
            ("if ($a > $b) { $b = $a; f(); }", "if ($a >= $b) { $b = $a; f(); }"),
            ("if ($a > $b) { $b += $a; }", "if ($a >= $b) { $b += $a; }"),
            ("if ($a > $b) { $b = $a; } else { f(); }", "if ($a >= $b) { $b = $a; } else { f(); }"),
        ] {
            integers().assert_mutants(CODE, code, &[mutant]);
        }

        assert_mutants(CODE, "return $a > $b ? $a : $b;", &["return $a >= $b ? $a : $b;"]);
        facts().with_type("$a", &[Kind::ANY_INTEGER]).with_type("$b", &[ANY_FLOAT]).assert_mutants(
            CODE,
            "return $a > $b ? $a : $b;",
            &["return $a >= $b ? $a : $b;"],
        );
    }
}
