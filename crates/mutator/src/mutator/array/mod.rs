use mago_syntax::cst::Expression;
use mago_syntax::cst::Node;

use crate::context::MutationContext;
use crate::facts::Kind;
use crate::mutator::utils::get_type;
use crate::mutator::utils::unwrap_parenthesized;

pub mod keep_first_array_item;
pub mod remove_array_item;
pub mod remove_spread;
pub mod remove_yield_key;
pub mod replace_array_check_with_true;
pub mod replace_double_arrow;
pub mod unwrap_spread_array;

pub use keep_first_array_item::*;
pub use remove_array_item::*;
pub use remove_spread::*;
pub use remove_yield_key::*;
pub use replace_array_check_with_true::*;
pub use replace_double_arrow::*;
pub use unwrap_spread_array::*;

/// Determines whether an expression is an array in the source code.
fn is_array_literal(expression: &Expression<'_>) -> bool {
    matches!(unwrap_parenthesized(expression), Expression::Array(_) | Expression::LegacyArray(_))
}

/// Determines whether an expression is certainly an array: it is written as one, or the facts give it no other type.
fn is_array(ctx: &MutationContext<'_, '_>, expression: &Expression<'_>) -> bool {
    is_array_literal(expression)
        || get_type(ctx, expression).is_some_and(|r#type| {
            !r#type.kinds().is_empty() && r#type.kinds().iter().all(|kind| matches!(kind, Kind::Array { .. }))
        })
}

/// Determines whether an expression is certainly an array without items.
fn is_empty_array(ctx: &MutationContext<'_, '_>, expression: &Expression<'_>) -> bool {
    match unwrap_parenthesized(expression) {
        Expression::Array(array) => array.elements.is_empty(),
        Expression::LegacyArray(array) => array.elements.is_empty(),
        _ => get_type(ctx, expression).and_then(|r#type| r#type.get_value()) == Some(Kind::EMPTY_ARRAY),
    }
}

/// Determines whether no code reads the value of the current node.
fn is_unused(ctx: &MutationContext<'_, '_>) -> bool {
    matches!(ctx.get_parent(), Some(Node::ExpressionStatement(_)))
}
