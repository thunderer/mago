use mago_span::HasSpan;
use mago_syntax::cst::Expression;
use mago_syntax::cst::If;
use mago_syntax::cst::Literal;
use mago_syntax::cst::Node;
use mago_syntax::cst::Statement;
use mago_syntax::cst::SwitchCase;

use crate::context::MutationContext;
use crate::mutator::r#loop::always_jumps;
use crate::mutator::r#loop::get_level;
use crate::mutator::utils::is_constant;
use crate::mutator::utils::unwrap_parenthesized;

pub mod negate_condition;
pub mod remove_match_arm;
pub mod remove_shared_case;
pub mod swap_ternary_branches;

pub use negate_condition::*;
pub use remove_match_arm::*;
pub use remove_shared_case::*;
pub use swap_ternary_branches::*;

/// A condition that selects one of two pieces of code.
struct Choice<'ctx, 'arena> {
    condition: &'ctx Expression<'arena>,
    /// Whether both values of the condition run the same code.
    is_same: bool,
}

/// Returns the choice that an `if`, an `elseif`, or a ternary makes.
fn get_choice<'ctx, 'arena>(
    ctx: &MutationContext<'ctx, 'arena>,
    node: Node<'ctx, 'arena>,
) -> Option<Choice<'ctx, 'arena>> {
    let (condition, r#if) = match node {
        Node::Conditional(conditional) => {
            let then = conditional.then.unwrap_or(conditional.condition);

            return Some(Choice {
                condition: conditional.condition,
                is_same: ctx.get_text(then.span()) == ctx.get_text(conditional.r#else.span()),
            });
        }
        Node::If(r#if) => (r#if.condition, r#if),
        Node::IfStatementBodyElseIfClause(clause) => (clause.condition, get_if(ctx)?),
        Node::IfColonDelimitedBodyElseIfClause(clause) => (clause.condition, get_if(ctx)?),
        _ => return None,
    };

    let mut branches = std::iter::once((r#if.condition, r#if.body.statements()))
        .chain(r#if.body.else_if_clauses())
        .skip_while(|(other, _)| !std::ptr::eq(*other, condition));

    let (_, statements) = branches.next()?;
    let has_next_condition = branches.next().is_some();
    let else_statements = r#if.body.else_statements().unwrap_or_default();

    Some(Choice {
        condition,
        is_same: !has_next_condition && get_code_texts(ctx, statements) == get_code_texts(ctx, else_statements),
    })
}

fn get_if<'ctx, 'arena>(ctx: &MutationContext<'ctx, 'arena>) -> Option<&'ctx If<'arena>> {
    ctx.parents().find_map(|node| match node {
        Node::If(r#if) => Some(r#if),
        _ => None,
    })
}

/// Returns the statements that do something, with the ones of a block in the place of the block.
fn get_code<'ast, 'arena>(statements: &'ast [Statement<'arena>]) -> Vec<&'ast Statement<'arena>> {
    let mut code = Vec::with_capacity(statements.len());
    for statement in statements {
        match statement {
            Statement::Noop(_) | Statement::OpeningTag(_) | Statement::ClosingTag(_) => {}
            Statement::Block(block) => code.extend(get_code(block.statements.as_slice())),
            statement => code.push(statement),
        }
    }

    code
}

fn get_code_texts<'ctx>(ctx: &MutationContext<'ctx, '_>, statements: &[Statement<'_>]) -> Vec<&'ctx [u8]> {
    get_code(statements).into_iter().map(|statement| ctx.get_text(statement.span())).collect()
}

/// Returns the cases of the `switch` around the current node, and the index of `case` in them.
fn get_cases<'ctx, 'arena>(
    ctx: &MutationContext<'ctx, 'arena>,
    case: &SwitchCase<'arena>,
) -> Option<(&'ctx [SwitchCase<'arena>], usize)> {
    let cases = ctx.parents().find_map(|node| match node {
        Node::Switch(switch) => Some(switch.body.cases()),
        _ => None,
    })?;

    Some((cases, cases.iter().position(|other| std::ptr::eq(other, case))?))
}

fn has_code(case: &SwitchCase<'_>) -> bool {
    !get_code(case.statements()).is_empty()
}

/// Determines whether a case runs the same statements as the case before it or after it, because one of them has none.
fn is_shared(cases: &[SwitchCase<'_>], index: usize) -> bool {
    let is_label = !has_code(&cases[index]) && index + 1 < cases.len();

    is_label || index.checked_sub(1).is_some_and(|previous| !has_code(&cases[previous]))
}

/// Determines whether a statement only leaves the `switch` around it.
fn is_switch_exit(statement: &Statement<'_>) -> bool {
    match statement {
        Statement::Break(node) => get_level(node.level) == 1,
        Statement::Continue(node) => get_level(node.level) == 1,
        _ => false,
    }
}

/// Returns the texts of the statements that run from the case at `index` on, until a jump or the end of the `switch`.
fn get_run<'ctx>(ctx: &MutationContext<'ctx, '_>, cases: &[SwitchCase<'_>], index: usize) -> Vec<&'ctx [u8]> {
    let mut run = Vec::new();
    for statement in cases[index..].iter().flat_map(|case| get_code(case.statements())) {
        if is_switch_exit(statement) {
            break;
        }

        run.push(ctx.get_text(statement.span()));
        if always_jumps(statement) {
            break;
        }
    }

    run
}

/// Determines whether a value that selects the case at `index` runs the same statements if this label does not exist.
///
/// The value then selects the `default`, or nothing. A later case can take the value too, unless both have fixed values.
fn runs_same_without_label(ctx: &MutationContext<'_, '_>, cases: &[SwitchCase<'_>], index: usize) -> bool {
    let run = get_run(ctx, cases, index);
    if cases[index].is_default() {
        return run.is_empty();
    }

    let default = cases.iter().position(SwitchCase::is_default);
    let default_run = default.map(|default| get_run(ctx, cases, default)).unwrap_or_default();
    let is_fixed = |case: &SwitchCase<'_>| case.expression().is_none_or(is_fixed_value);

    default_run == run
        && (index + 1..cases.len())
            .all(|later| (is_fixed(&cases[index]) && is_fixed(&cases[later])) || get_run(ctx, cases, later) == run)
}

/// Determines whether an expression is a literal or a constant, with or without a sign.
fn is_fixed_value(expression: &Expression<'_>) -> bool {
    match unwrap_parenthesized(expression) {
        Expression::Literal(Literal::Integer(_) | Literal::Float(_) | Literal::String(_)) => true,
        Expression::UnaryPrefix(unary) => unary.operator.is_arithmetic() && is_fixed_value(unary.operand),
        expression => is_constant(expression),
    }
}
