use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::cst::Binary;
use mago_syntax::cst::BinaryOperator;
use mago_syntax::cst::Construct;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Node;

use crate::context::MutationContext;
use crate::mutator::utils::is_negation;
use crate::mutator::utils::unwrap_parenthesized;

pub mod flip_boolean;
pub mod negate_logical_chain;
pub mod negate_logical_operand;
pub mod remove_logical_not;
pub mod swap_logical_operator;

pub use flip_boolean::*;
pub use negate_logical_chain::*;
pub use negate_logical_operand::*;
pub use remove_logical_not::*;
pub use swap_logical_operator::*;

/// The operation that a chain of operands has. `&&` and `and` differ only in their precedence, and so do `||` and `or`.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum LogicalOperation {
    And,
    Or,
}

impl LogicalOperation {
    const fn of(binary: &Binary<'_>) -> Option<Self> {
        match binary.operator {
            BinaryOperator::And(_) | BinaryOperator::LowAnd(_) => Some(Self::And),
            BinaryOperator::Or(_) | BinaryOperator::LowOr(_) => Some(Self::Or),
            _ => None,
        }
    }

    /// Returns the operation of an expression that is a chain.
    fn of_expression(expression: &Expression<'_>) -> Option<Self> {
        match unwrap_parenthesized(expression) {
            Expression::Binary(binary) => Self::of(binary),
            _ => None,
        }
    }
}

/// Returns the operands of the chain that starts at `binary`, the current node, from left to right.
///
/// There is no answer if the node is not a chain, or is a part of a longer chain of the same operation.
fn get_chain<'arena>(
    ctx: &MutationContext<'_, 'arena>,
    binary: &Binary<'arena>,
) -> Option<Vec<&'arena Expression<'arena>>> {
    let operation = LogicalOperation::of(binary)?;
    if matches!(ctx.get_parent(), Some(Node::Binary(parent)) if LogicalOperation::of(parent) == Some(operation)) {
        return None;
    }

    let mut operands = Vec::new();
    collect_operands(binary, operation, &mut operands);

    Some(operands)
}

fn collect_operands<'arena>(
    binary: &Binary<'arena>,
    operation: LogicalOperation,
    operands: &mut Vec<&'arena Expression<'arena>>,
) {
    for operand in [binary.lhs, binary.rhs] {
        match unwrap_parenthesized(operand) {
            Expression::Binary(inner) if LogicalOperation::of(inner) == Some(operation) => {
                collect_operands(inner, operation, operands);
            }
            _ => operands.push(operand),
        }
    }
}

/// Returns the operands of a chain, as [`get_chain`] does, without the ones whose value has no effect.
fn get_effective_operands<'arena>(
    ctx: &MutationContext<'_, 'arena>,
    binary: &Binary<'arena>,
) -> Option<Vec<&'arena Expression<'arena>>> {
    let mut operands = get_chain(ctx, binary)?;
    if is_value_unused(ctx, binary.span()) {
        operands.pop();
    }

    operands.retain(|operand| has_value(operand));

    Some(operands)
}

/// Determines whether no code uses the value of the current node, at `span`.
///
/// This is an expression that is a statement, and the last operand of a chain that is one, such as `g()` in
/// `f() && g();`.
fn is_value_unused(ctx: &MutationContext<'_, '_>, span: Span) -> bool {
    for parent in ctx.parents() {
        match parent {
            Node::ExpressionStatement(_) => return true,
            Node::Binary(binary)
                if LogicalOperation::of(binary).is_some() && span.is_after(&binary.operator.span().end) => {}
            _ => return false,
        }
    }

    false
}

/// Determines whether the code after an expression can run, and get its value.
fn has_value(expression: &Expression<'_>) -> bool {
    !matches!(
        unwrap_parenthesized(expression),
        Expression::Throw(_) | Expression::Construct(Construct::Exit(_) | Construct::Die(_))
    )
}

/// Returns the text of an operand with `!` in front of it.
fn get_negated_operand<'arena>(ctx: &MutationContext<'_, 'arena>, operand: &Expression<'arena>) -> Vec<u8> {
    match operand {
        Expression::Construct(Construct::Isset(_) | Construct::Empty(_)) => {
            [b"!".as_slice(), ctx.get_text(operand.span())].concat()
        }
        _ => ctx.get_negated_text(operand),
    }
}

/// Determines whether the opposite of the current node, at `span`, does the same as another change of the code around it.
///
/// The removal of a `!` in front of it does the same, and so does a swap of the two values of a ternary.
fn is_negated_by_parent(ctx: &MutationContext<'_, '_>, span: Span) -> bool {
    match ctx.get_parent() {
        Some(Node::Conditional(conditional)) => {
            conditional.then.is_some() && conditional.condition.span().contains(&span.start)
        }
        parent => is_negation(parent),
    }
}
