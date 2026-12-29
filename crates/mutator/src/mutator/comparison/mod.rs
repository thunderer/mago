use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::cst::Conditional;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Node;

use crate::context::MutationContext;
use crate::facts::Type;
use crate::mutator::utils::get_argument;
use crate::mutator::utils::get_literal_value;
use crate::mutator::utils::is_negation;
use crate::mutator::utils::unwrap_parenthesized;

pub mod negate_comparison;
pub mod negate_instanceof;
pub mod shift_comparison_boundary;
pub mod swap_spaceship_operands;

pub use negate_comparison::*;
pub use negate_instanceof::*;
pub use shift_comparison_boundary::*;
pub use swap_spaceship_operands::*;

/// Returns the type of an expression, from its text if it is a literal, and from the facts if it is not.
fn get_type(ctx: &MutationContext<'_, '_>, expression: &Expression<'_>) -> Option<Type> {
    let expression = unwrap_parenthesized(expression);

    get_literal_value(expression).map(|value| Type::new(vec![value])).or_else(|| ctx.facts.get_type(expression.span()))
}

/// Determines whether the expression at `span` is the condition of a ternary that has a value for both results.
fn is_condition_of(conditional: &Conditional<'_>, span: Span) -> bool {
    conditional.then.is_some() && unwrap_parenthesized(conditional.condition).span() == span
}

/// Determines whether the opposite of the current node, at `span`, does the same as another change of the code around it.
///
/// The removal of a `!` in front of it does the same, and so does a swap of the values of a ternary.
fn is_negated_by_parent(ctx: &MutationContext<'_, '_>, span: Span) -> bool {
    let parent = ctx.get_parent();

    is_negation(parent) || matches!(parent, Some(Node::Conditional(conditional)) if is_condition_of(conditional, span))
}

/// The functions whose parameter `strict` selects `===` in the place of `==`.
const SEARCHES: &[&str] = &["array_keys", "array_search", "in_array"];

/// Determines whether the current node, at `span`, is the `strict` argument of a search.
pub(in crate::mutator) fn is_strictness(ctx: &MutationContext<'_, '_>, span: Span) -> bool {
    let Some(Node::FunctionCall(call)) = ctx.parents().nth(1) else {
        return false;
    };

    ctx.is_function_named(call.function, SEARCHES)
        && get_argument(&call.argument_list, 2, "strict").is_some_and(|strict| strict.span().contains(&span.start))
}
