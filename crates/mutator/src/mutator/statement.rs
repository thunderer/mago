use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::cst::Node;
use mago_syntax::cst::Statement;
use mago_syntax::cst::Terminator;

use crate::context::MutationContext;
use crate::generator::is_function_like;
use crate::mutator::r#loop::get_level;
use crate::mutator::utils::is_unbraced_body;

/// What PHP runs after a statement that lets the code go on.
#[derive(Debug, Clone, Copy)]
pub(in crate::mutator) enum Next<'ctx, 'arena> {
    /// A statement of the same function or file.
    Statement(&'ctx Statement<'arena>),
    /// The next iteration of a loop, or the jump that a `finally` clause interrupts.
    Jump,
    /// Nothing: the function or the file ends.
    End,
}

/// Returns what PHP runs after the current node, a statement at `span`, if the statement does not jump.
///
/// A `break` that comes next leads to the code after its loop or its `switch`. The statements of a `finally` clause do
/// not count, because they run after a jump too.
pub(in crate::mutator) fn get_next<'ctx, 'arena>(
    ctx: &MutationContext<'ctx, 'arena>,
    span: Span,
) -> Next<'ctx, 'arena> {
    let mut current = span;
    let mut levels = 0;
    for ancestor in ctx.ancestors().iter().rev() {
        if is_function_like(ancestor) {
            return Next::End;
        }

        let is_loop = matches!(ancestor, Node::DoWhile(_) | Node::For(_) | Node::Foreach(_) | Node::While(_));
        if levels > 0 {
            levels -= usize::from(is_loop || matches!(ancestor, Node::Switch(_)));
        } else if is_loop || matches!(ancestor, Node::TryFinallyClause(_)) {
            return Next::Jump;
        } else {
            match find_statement_after(*ancestor, current) {
                Some(Statement::Break(node)) => levels = get_level(node.level),
                Some(statement) => return Next::Statement(statement),
                None => {}
            }
        }

        current = ancestor.span();
    }

    Next::End
}

/// Returns the first statement of a list that runs code after `span`. A later `case` of a `switch` is a part of its list.
fn find_statement_after<'ctx, 'arena>(list: Node<'ctx, 'arena>, span: Span) -> Option<&'ctx Statement<'arena>> {
    let mut next = None;
    list.visit_children(|child| {
        if next.is_none() && child.span().start >= span.end {
            next = match child {
                Node::Statement(statement) if runs_code(statement) => Some(statement),
                Node::SwitchCase(case) => case.statements().iter().find(|statement| runs_code(statement)),
                _ => None,
            };
        }
    });

    next
}

/// Determines whether a statement does something when PHP comes to it.
fn runs_code(statement: &Statement<'_>) -> bool {
    match statement {
        Statement::Class(_)
        | Statement::Enum(_)
        | Statement::Function(_)
        | Statement::Interface(_)
        | Statement::Label(_)
        | Statement::Trait(_)
        | Statement::Use(_) => false,
        statement => !is_empty(std::slice::from_ref(statement)),
    }
}

/// Removes the current node, a statement at `span`.
///
/// The terminator stays when it is a closing tag, or when the statement is a body that cannot be left out.
pub(in crate::mutator) fn propose_statement_removal(
    ctx: &mut MutationContext<'_, '_>,
    span: Span,
    terminator: &Terminator<'_>,
) {
    if terminator.is_semicolon() && !is_unbraced_body(ctx) {
        ctx.propose(span, "");
    } else {
        ctx.propose(span.to_end(terminator.span().start), "");
    }
}

pub(in crate::mutator) const fn is_empty_statement(statement: &Statement<'_>) -> bool {
    matches!(statement, Statement::Noop(_) | Statement::OpeningTag(_) | Statement::ClosingTag(_))
}

/// Determines whether a list has only empty statements and blocks.
pub(in crate::mutator) fn is_empty(statements: &[Statement<'_>]) -> bool {
    statements.iter().all(|statement| match statement {
        Statement::Block(block) => is_empty(block.statements.as_slice()),
        statement => is_empty_statement(statement),
    })
}
