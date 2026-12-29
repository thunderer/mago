use mago_span::HasSpan;
use mago_syntax::cst::Binary;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Literal;

use crate::context::MutationContext;
use crate::facts::Kind;
use crate::mutator::utils::unwrap_parenthesized;

pub mod remove_concat_operand;
pub mod replace_multibyte_function;
pub mod swap_concat_operands;

pub use remove_concat_operand::*;
pub use replace_multibyte_function::*;
pub use swap_concat_operands::*;

/// Returns the operands of a chain of `.`, if the expression is one.
fn get_concatenation<'ast, 'arena>(expression: &'ast Expression<'arena>) -> Option<&'ast Binary<'arena>> {
    match unwrap_parenthesized(expression) {
        Expression::Binary(binary) if binary.operator.is_concatenation() => Some(binary),
        _ => None,
    }
}

/// Returns the operand that is directly on the left of the operator of a concatenation.
///
/// In `$a . $b . $c`, this is `$b` for the second operator.
fn get_left_neighbor<'arena>(binary: &Binary<'arena>) -> &'arena Expression<'arena> {
    match get_concatenation(binary.lhs) {
        Some(lhs) => lhs.rhs,
        None => binary.lhs,
    }
}

/// Returns the text of an expression, if the literal or the analyzer gives one.
fn get_known_text(ctx: &MutationContext<'_, '_>, expression: &Expression<'_>) -> Option<Vec<u8>> {
    let expression = unwrap_parenthesized(expression);
    if let Expression::Literal(Literal::String(literal)) = expression {
        return literal.value.map(<[u8]>::to_vec);
    }

    match ctx.facts.get_type(expression.span())?.get_value()? {
        Kind::Text(text) => Some(text.as_bytes().to_vec()),
        _ => None,
    }
}
