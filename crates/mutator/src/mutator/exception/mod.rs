use mago_syntax::cst::Expression;
use mago_syntax::cst::Hint;
use mago_syntax::cst::Identifier;
use mago_syntax::cst::Statement;
use mago_syntax::cst::Try;
use mago_syntax::cst::TryCatchClause;

use crate::context::MutationContext;
use crate::mutator::statement::is_empty_statement;
use crate::mutator::utils::get_variable_name;
use crate::mutator::utils::unwrap_parenthesized;

pub mod inline_finally;
pub mod remove_catch;
pub mod remove_catch_type;
pub mod remove_finally;
pub mod remove_throw;

pub use inline_finally::*;
pub use remove_catch::*;
pub use remove_catch_type::*;
pub use remove_finally::*;
pub use remove_throw::*;

/// The exception classes of PHP that have a parent class with the same constructor, and this parent class.
const PARENT_EXCEPTIONS: &[(&str, &str)] = &[
    ("ArgumentCountError", "TypeError"),
    ("ArithmeticError", "Error"),
    ("AssertionError", "Error"),
    ("BadFunctionCallException", "LogicException"),
    ("BadMethodCallException", "BadFunctionCallException"),
    ("CompileError", "Error"),
    ("DateError", "Error"),
    ("DateException", "Exception"),
    ("DateInvalidOperationException", "DateException"),
    ("DateInvalidTimeZoneException", "DateException"),
    ("DateMalformedIntervalStringException", "DateException"),
    ("DateMalformedPeriodStringException", "DateException"),
    ("DateMalformedStringException", "DateException"),
    ("DateObjectError", "DateError"),
    ("DateRangeError", "DateError"),
    ("DivisionByZeroError", "ArithmeticError"),
    ("DomainException", "LogicException"),
    ("DOMException", "Exception"),
    ("IntlException", "Exception"),
    ("InvalidArgumentException", "LogicException"),
    ("JsonException", "Exception"),
    ("LengthException", "LogicException"),
    ("LogicException", "Exception"),
    ("OutOfBoundsException", "RuntimeException"),
    ("OutOfRangeException", "LogicException"),
    ("OverflowException", "RuntimeException"),
    ("ParseError", "CompileError"),
    ("PDOException", "RuntimeException"),
    ("PharException", "Exception"),
    ("Random\\BrokenRandomEngineError", "Random\\RandomError"),
    ("Random\\RandomError", "Error"),
    ("Random\\RandomException", "Exception"),
    ("RangeException", "RuntimeException"),
    ("ReflectionException", "Exception"),
    ("RuntimeException", "Exception"),
    ("SodiumException", "Exception"),
    ("SQLite3Exception", "Exception"),
    ("TypeError", "Error"),
    ("UnderflowException", "RuntimeException"),
    ("UnexpectedValueException", "RuntimeException"),
    ("UnhandledMatchError", "Error"),
    ("ValueError", "Error"),
];

/// Returns the exception classes that a `catch` clause names.
fn get_caught_types<'ast, 'arena>(clause: &'ast TryCatchClause<'arena>) -> Vec<&'ast Identifier<'arena>> {
    let mut types = Vec::new();
    collect_class_names(&clause.hint, &mut types);

    types
}

/// Returns the exception classes that the clauses before a `catch` clause name.
fn get_earlier_types<'ast, 'arena>(
    r#try: &'ast Try<'arena>,
    clause: &TryCatchClause<'arena>,
) -> Vec<&'ast Identifier<'arena>> {
    r#try
        .catch_clauses
        .iter()
        .take_while(|earlier| !std::ptr::eq(*earlier, clause))
        .flat_map(get_caught_types)
        .collect()
}

fn collect_class_names<'ast, 'arena>(hint: &'ast Hint<'arena>, names: &mut Vec<&'ast Identifier<'arena>>) {
    match hint {
        Hint::Union(union) => {
            collect_class_names(union.left, names);
            collect_class_names(union.right, names);
        }
        Hint::Identifier(name) => names.push(name),
        _ => {}
    }
}

/// Determines whether one of the caught classes is the given exception class, or an ancestor of it.
fn is_caught(ctx: &MutationContext<'_, '_>, caught: &[&Identifier<'_>], class: &[u8]) -> bool {
    let is_known = |name: &&Identifier<'_>| {
        ctx.resolved_names.resolve(*name).is_some_and(|name| {
            name.eq_ignore_ascii_case(class)
                || name.eq_ignore_ascii_case(b"Throwable")
                || ctx.facts.is_subclass(class, name)
        })
    };

    caught.iter().any(is_known)
        || PARENT_EXCEPTIONS.iter().any(|(name, parent)| {
            name.as_bytes().eq_ignore_ascii_case(class) && is_caught(ctx, caught, parent.as_bytes())
        })
}

/// Determines whether the clauses before a `catch` clause take all of its exceptions.
fn is_unreachable(ctx: &MutationContext<'_, '_>, r#try: &Try<'_>, clause: &TryCatchClause<'_>) -> bool {
    let earlier = get_earlier_types(r#try, clause);

    get_caught_types(clause)
        .into_iter()
        .all(|r#type| ctx.resolved_names.resolve(r#type).is_some_and(|name| is_caught(ctx, &earlier, name)))
}

/// Determines whether a clause is the last `catch` clause of a `try` statement.
fn is_last_catch(r#try: &Try<'_>, clause: &TryCatchClause<'_>) -> bool {
    r#try.catch_clauses.last().is_some_and(|last| std::ptr::eq(last, clause))
}

/// Determines whether the first statement of a `catch` clause throws the exception.
fn is_rethrow(clause: &TryCatchClause<'_>) -> bool {
    let first = clause.block.statements.iter().find(|statement| !is_empty_statement(statement));

    matches!(
        (first, &clause.variable),
        (Some(Statement::Expression(statement)), Some(variable))
            if matches!(
                unwrap_parenthesized(statement.expression),
                Expression::Throw(throw) if get_variable_name(throw.exception) == Some(variable.name)
            )
    )
}
