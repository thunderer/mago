use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::cst::ArrayElement;
use mago_syntax::cst::Construct;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Literal;
use mago_syntax::cst::Node;
use mago_syntax::cst::Statement;

use crate::context::MutationContext;
use crate::generator::is_function_like;
use crate::mutator::r#return::has_yield;
use crate::mutator::utils::get_boolean;
use crate::mutator::utils::unwrap_parenthesized;

pub mod skip_loop;
pub mod swap_loop_jump;

pub use skip_loop::*;
pub use swap_loop_jump::*;

/// Determines whether an endless loop around the current node has its only way out at `lost`.
pub(in crate::mutator) fn is_only_exit(ctx: &MutationContext<'_, '_>, lost: Span) -> bool {
    ctx.parents().take_while(|node| !is_function_like(node)).any(|node| loses_exit(node, lost))
}

/// Determines whether a node is an endless loop that nothing can leave without the code at `lost`.
///
/// The caller of a generator can leave a loop at each `yield`.
fn loses_exit(node: Node<'_, '_>, lost: Span) -> bool {
    is_endless(node) && !has_yield(node) && can_leave_loop(node, None) && !can_leave_loop(node, Some(lost))
}

/// Determines whether the condition of a loop is always true.
pub(in crate::mutator) fn is_endless(node: Node<'_, '_>) -> bool {
    match node {
        Node::DoWhile(_) | Node::For(_) | Node::While(_) => {
            get_condition(node).is_none_or(|condition| get_truth(condition) == Some(true))
        }
        _ => false,
    }
}

/// Returns the condition that decides whether a loop goes on. In a `for` loop, it is the last one of the list.
fn get_condition<'arena>(node: Node<'_, 'arena>) -> Option<&'arena Expression<'arena>> {
    match node {
        Node::DoWhile(r#loop) => Some(r#loop.condition),
        Node::For(r#loop) => r#loop.conditions.last().copied(),
        Node::While(r#loop) => Some(r#loop.condition),
        _ => None,
    }
}

/// Returns the value of a condition that is a boolean or an integer.
pub(in crate::mutator) fn get_truth(condition: &Expression<'_>) -> Option<bool> {
    match unwrap_parenthesized(condition) {
        Expression::Literal(Literal::Integer(integer)) => integer.value.map(|value| value != 0),
        condition => get_boolean(condition),
    }
}

/// Determines whether the text of a loop shows that its body runs once at most.
fn has_one_iteration(node: Node<'_, '_>) -> bool {
    match node {
        Node::Foreach(r#loop) => {
            matches!(get_elements(r#loop.expression), Some([] | [ArrayElement::KeyValue(_) | ArrayElement::Value(_)]))
        }
        node => get_condition(node).is_some_and(|condition| get_truth(condition) == Some(false)),
    }
}

/// Returns the elements of an expression that is written as an array.
fn get_elements<'ast, 'arena>(expression: &'ast Expression<'arena>) -> Option<&'ast [ArrayElement<'arena>]> {
    match unwrap_parenthesized(expression) {
        Expression::Array(array) => Some(array.elements.as_slice()),
        Expression::LegacyArray(array) => Some(array.elements.as_slice()),
        _ => None,
    }
}

/// Determines whether the code of a loop, without the part at `lost`, has a statement or an expression that leaves it.
///
/// A call can also leave the loop with an exception, and a consumer can stop a generator, but the code does not show it.
pub(in crate::mutator) fn can_leave_loop(r#loop: Node<'_, '_>, lost: Option<Span>) -> bool {
    has_jump(r#loop, &|node, depth| {
        let is_exit = match node {
            Node::Return(_) | Node::Throw(_) | Node::Goto(_) | Node::ExitConstruct(_) | Node::DieConstruct(_) => true,
            Node::Break(node) => get_level(node.level) > depth,
            Node::Continue(node) => get_level(node.level) > depth + 1,
            _ => false,
        };

        is_exit && lost.is_none_or(|lost| !(lost.start <= node.span().start && node.span().end <= lost.end))
    })
}

/// Determines whether a `continue` in the code of a loop starts the next iteration of this loop.
fn can_continue_loop(r#loop: Node<'_, '_>) -> bool {
    has_jump(r#loop, &|node, depth| matches!(node, Node::Continue(node) if get_level(node.level) == depth + 1))
}

fn has_jump(r#loop: Node<'_, '_>, is_jump: &dyn Fn(Node<'_, '_>, usize) -> bool) -> bool {
    let mut has_jump = false;
    r#loop.visit_children(|child| has_jump = has_jump || has_jump_at(child, 0, is_jump));

    has_jump
}

/// Determines whether a node has a jump in the same function. `depth` is the number of loops and `switch` statements
/// between the node and the loop.
fn has_jump_at(node: Node<'_, '_>, depth: usize, is_jump: &dyn Fn(Node<'_, '_>, usize) -> bool) -> bool {
    if is_jump(node, depth) {
        return true;
    }

    let depth = match node {
        Node::DoWhile(_) | Node::For(_) | Node::Foreach(_) | Node::Switch(_) | Node::While(_) => depth + 1,
        Node::Class(_) | Node::Interface(_) | Node::Trait(_) | Node::Enum(_) | Node::AnonymousClass(_) => return false,
        node if is_function_like(&node) => return false,
        _ => depth,
    };

    let mut has_jump = false;
    node.visit_children(|child| has_jump = has_jump || has_jump_at(child, depth, is_jump));

    has_jump
}

/// Returns the number of loops and `switch` statements that a `break` or a `continue` counts.
pub(in crate::mutator) fn get_level(level: Option<&Expression<'_>>) -> usize {
    match level.map(unwrap_parenthesized) {
        Some(Expression::Literal(Literal::Integer(integer))) => {
            integer.value.and_then(|value| usize::try_from(value).ok()).unwrap_or(1)
        }
        _ => 1,
    }
}

/// Determines whether the code after a statement never runs, because of a jump in every branch of it.
pub(in crate::mutator) fn always_jumps(statement: &Statement<'_>) -> bool {
    let has_jump = |statements: &[Statement<'_>]| statements.iter().any(always_jumps);

    match statement {
        Statement::Break(_) | Statement::Continue(_) | Statement::Goto(_) | Statement::Return(_) => true,
        Statement::Expression(statement) => matches!(
            unwrap_parenthesized(statement.expression),
            Expression::Throw(_) | Expression::Construct(Construct::Exit(_) | Construct::Die(_))
        ),
        Statement::Block(block) => has_jump(block.statements.as_slice()),
        Statement::If(r#if) => {
            has_jump(r#if.body.statements())
                && r#if.body.else_if_statements().into_iter().all(has_jump)
                && r#if.body.else_statements().is_some_and(has_jump)
        }
        Statement::Try(r#try) => {
            let is_finally_left =
                r#try.finally_clause.as_ref().is_some_and(|clause| has_jump(clause.block.statements.as_slice()));

            is_finally_left
                || (has_jump(r#try.block.statements.as_slice())
                    && r#try.catch_clauses.iter().all(|clause| has_jump(clause.block.statements.as_slice())))
        }
        _ => false,
    }
}
