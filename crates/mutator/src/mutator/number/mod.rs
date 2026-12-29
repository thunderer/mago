use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::cst::BinaryOperator;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Literal;
use mago_syntax::cst::LiteralFloat;
use mago_syntax::cst::LiteralInteger;
use mago_syntax::cst::Node;
use mago_syntax::cst::UnaryPrefixOperator;
use mago_syntax::token::Precedence;

use crate::context::MutationContext;
use crate::facts::Kind;
use crate::mutator::utils::get_enclosing_loops;
use crate::mutator::utils::unwrap_parenthesized;

pub mod decrement_number;
pub mod increment_number;
pub mod negate_returned_number;

pub use decrement_number::*;
pub use increment_number::*;
pub use negate_returned_number::*;

enum Number {
    Integer(i128),
    Float(f64),
}

/// Proposes a mutant that adds `step` to the number at the current node.
///
/// A literal with a minus sign in front of it is one negative number.
#[allow(clippy::float_arithmetic)]
fn propose_shifted_number(ctx: &mut MutationContext<'_, '_>, node: Node<'_, '_>, step: i8) {
    let Some((span, number, is_signed)) = get_number(ctx, node) else {
        return;
    };

    let text = match number {
        Number::Integer(value) => {
            let shifted = value + i128::from(step);
            if shifted.unsigned_abs() > u128::from(i64::MAX.unsigned_abs())
                || !is_valid_level(ctx, shifted)
                || is_boundary_mutant(ctx, span, step)
            {
                return;
            }

            shifted.to_string()
        }
        Number::Float(value) => {
            let shifted = value + f64::from(step);
            if !shifted.is_finite() || shifted == value {
                return;
            }

            format!("{shifted:?}")
        }
    };

    if matches!(ctx.get_parent(), Some(Node::DeclareItem(_))) {
        return;
    }

    if text.starts_with('-') && !is_signed && ctx.needs_parentheses(span, Precedence::ErrorControl) {
        ctx.propose_operator(span, format!("({text})").as_bytes());
    } else {
        ctx.propose_operator(span, text.as_bytes());
    }
}

/// Returns the place and the value of the number at a node, and whether a minus sign is a part of it.
#[allow(clippy::float_arithmetic)]
fn get_number(ctx: &MutationContext<'_, '_>, node: Node<'_, '_>) -> Option<(Span, Number, bool)> {
    let is_negation = |operator: &UnaryPrefixOperator<'_>| matches!(operator, UnaryPrefixOperator::Negation(_));
    let is_operand_of_minus =
        || matches!(ctx.get_parent(), Some(Node::UnaryPrefix(unary)) if is_negation(&unary.operator));

    match node {
        Node::LiteralInteger(integer) if !is_operand_of_minus() => {
            Some((integer.span, Number::Integer(get_integer(integer)?), false))
        }
        Node::LiteralFloat(float) if !is_operand_of_minus() => {
            Some((float.span, Number::Float(get_float(float)), false))
        }
        Node::UnaryPrefix(unary) if is_negation(&unary.operator) => match unary.operand {
            Expression::Literal(Literal::Integer(integer)) => {
                Some((unary.span(), Number::Integer(-get_integer(integer)?), true))
            }
            Expression::Literal(Literal::Float(float)) => Some((unary.span(), Number::Float(-get_float(float)), true)),
            _ => None,
        },
        _ => None,
    }
}

/// Returns the value of an integer, unless PHP reads the literal as a float.
fn get_integer(integer: &LiteralInteger<'_>) -> Option<i128> {
    integer.value.and_then(|value| i64::try_from(value).ok()).map(i128::from)
}

const fn get_float(float: &LiteralFloat<'_>) -> f64 {
    float.value.0
}

/// Determines whether a value can be the number of loops that `break` or `continue` leaves, if the current node is one.
fn is_valid_level(ctx: &MutationContext<'_, '_>, value: i128) -> bool {
    !matches!(ctx.get_parent(), Some(Node::Break(_) | Node::Continue(_)))
        || (1..=get_enclosing_loops(ctx).count() as i128).contains(&value)
}

/// Determines whether a step gives the same mutant as a change of `>` to `>=`, or of `<` to `<=`, and back.
///
/// For integers, `$a > 5` with `>=` is `$a > 4`. This is certain only if the other operand is always an integer.
fn is_boundary_mutant(ctx: &MutationContext<'_, '_>, number: Span, step: i8) -> bool {
    let Some(Node::Binary(binary)) = ctx.get_parent() else {
        return false;
    };

    let is_right = binary.rhs.span() == number;
    let other = if is_right { binary.lhs } else { binary.rhs };
    let moves_down = match binary.operator {
        BinaryOperator::GreaterThan(_) | BinaryOperator::LessThanOrEqual(_) => is_right,
        BinaryOperator::GreaterThanOrEqual(_) | BinaryOperator::LessThan(_) => !is_right,
        _ => return false,
    };

    (step < 0) == moves_down
        && ctx
            .facts
            .get_type(other.span())
            .is_some_and(|r#type| r#type.kinds().iter().all(|kind| matches!(kind, Kind::Integer(..))))
}

/// Determines whether an expression is a number in the code, without a minus sign.
fn is_literal_number(expression: &Expression<'_>) -> bool {
    matches!(unwrap_parenthesized(expression), Expression::Literal(Literal::Integer(_) | Literal::Float(_)))
}

/// Determines whether an expression always has the value zero.
fn is_zero(ctx: &MutationContext<'_, '_>, expression: &Expression<'_>) -> bool {
    match unwrap_parenthesized(expression) {
        Expression::Literal(Literal::Integer(integer)) => integer.value == Some(0),
        Expression::Literal(Literal::Float(float)) => float.value.0 == 0.0,
        expression => ctx
            .facts
            .get_type(expression.span())
            .and_then(|r#type| r#type.get_value())
            .is_some_and(|value| matches!(value, Kind::Integer(0, 0)) || value == Kind::Float(Some(0.0))),
    }
}

#[cfg(test)]
mod tests {
    use crate::facts::Kind;
    use crate::tests::assert_mutants;
    use crate::tests::facts::facts;

    const UP: &str = "increment-number";
    const DOWN: &str = "decrement-number";

    #[test]
    fn a_number_moves_by_one() {
        assert_mutants(UP, "f(5);", &["f(6);"]);
        assert_mutants(DOWN, "f(5);", &["f(4);"]);
        assert_mutants(UP, "f(0x10);", &["f(17);"]);
        assert_mutants(DOWN, "f(1_000);", &["f(999);"]);
        assert_mutants(UP, "f(1.5);", &["f(2.5);"]);
        assert_mutants(DOWN, "f(1.0);", &["f(0.0);"]);
        assert_mutants(UP, "f(1e3);", &["f(1001.0);"]);
    }

    #[test]
    fn a_minus_sign_is_a_part_of_the_number() {
        assert_mutants(UP, "f(-1);", &["f(0);"]);
        assert_mutants(DOWN, "f(-1);", &["f(-2);"]);
        assert_mutants(UP, "f(-0.5);", &["f(0.5);"]);
        assert_mutants(DOWN, "f(-0.5);", &["f(-1.5);"]);
        assert_mutants(UP, "f($a - 3);", &["f($a - 4);"]);
        assert_mutants(UP, "f($a - -3);", &["f($a - -2);"]);
    }

    #[test]
    fn a_new_minus_sign_keeps_the_grouping_and_the_tokens() {
        assert_mutants(DOWN, "f(0);", &["f(-1);"]);
        assert_mutants(DOWN, "f(0 ** $a);", &["f((-1) ** $a);"]);
        assert_mutants(DOWN, "f($a-0);", &["f($a- -1);"]);
        assert_mutants(DOWN, "f(0.5 ** $a);", &["f((-0.5) ** $a);"]);
    }

    #[test]
    fn an_integer_stays_an_integer() {
        assert_mutants(UP, "f(9223372036854775807);", &[]);
        assert_mutants(DOWN, "f(9223372036854775807);", &["f(9223372036854775806);"]);
        assert_mutants(DOWN, "f(-9223372036854775807);", &[]);
        assert_mutants(UP, "f(9223372036854775808);", &[]);
    }

    #[test]
    fn a_float_that_cannot_move_is_ignored() {
        assert_mutants(UP, "f(1e300);", &[]);
        assert_mutants(DOWN, "f(1e300);", &[]);
    }

    #[test]
    fn a_jump_keeps_a_level_that_exists() {
        assert_mutants(UP, "while ($a) { break 1; }", &[]);
        assert_mutants(DOWN, "while ($a) { break 1; }", &[]);
        assert_mutants(UP, "while ($a) { while ($b) { continue 1; } }", &["while ($a) { while ($b) { continue 2; } }"]);
        assert_mutants(DOWN, "while ($a) { while ($b) { break 2; } }", &["while ($a) { while ($b) { break 1; } }"]);
    }

    #[test]
    fn a_setting_of_the_file_is_ignored() {
        assert_mutants(UP, "declare(strict_types=0);", &[]);
        assert_mutants(DOWN, "declare(strict_types=1);", &[]);
    }

    #[test]
    fn the_copy_of_a_boundary_mutant_is_left_out_for_integers() {
        let integers = || facts().with_type("$a", &[Kind::ANY_INTEGER]);

        for (code, copy, other, mutant) in [
            ("$a > 5;", DOWN, UP, "$a > 6;"),
            ("$a <= 5;", DOWN, UP, "$a <= 6;"),
            ("$a >= 5;", UP, DOWN, "$a >= 4;"),
            ("$a < 5;", UP, DOWN, "$a < 4;"),
            ("5 < $a;", DOWN, UP, "6 < $a;"),
            ("5 >= $a;", DOWN, UP, "6 >= $a;"),
            ("5 <= $a;", UP, DOWN, "4 <= $a;"),
            ("5 > $a;", UP, DOWN, "4 > $a;"),
            ("$a > -5;", DOWN, UP, "$a > -4;"),
        ] {
            integers().assert_mutants(copy, code, &[]);
            integers().assert_mutants(other, code, &[mutant]);
        }
    }

    #[test]
    fn both_steps_stay_if_the_other_side_can_be_a_fraction() {
        assert_mutants(DOWN, "$a > 5;", &["$a > 4;"]);
        facts().with_type("$a", &[Kind::ANY_INTEGER, Kind::Float(None)]).assert_mutants(DOWN, "$a > 5;", &["$a > 4;"]);
        facts().with_type("$a", &[Kind::ANY_INTEGER]).assert_mutants(DOWN, "$a == 5;", &["$a == 4;"]);
        facts().with_type("$a", &[Kind::Float(None)]).assert_mutants(UP, "$a < 0.5;", &["$a < 1.5;"]);
    }
}
