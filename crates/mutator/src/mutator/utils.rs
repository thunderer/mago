use std::borrow::Cow;

use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::cst::Access;
use mago_syntax::cst::Argument;
use mago_syntax::cst::ArgumentList;
use mago_syntax::cst::BinaryOperator;
use mago_syntax::cst::Expression;
use mago_syntax::cst::FunctionCall;
use mago_syntax::cst::Hint;
use mago_syntax::cst::Literal;
use mago_syntax::cst::Node;
use mago_syntax::cst::TokenSeparatedSequence;
use mago_syntax::cst::UnaryPrefixOperator;
use mago_syntax::cst::Variable;
use mago_text_edit::TextEdit;
use mago_word::Word;

use crate::context::MutationContext;
use crate::facts::Kind;
use crate::facts::Type;
use crate::generator::is_function_like;

pub(crate) fn unwrap_parenthesized<'ast, 'arena>(mut expression: &'ast Expression<'arena>) -> &'ast Expression<'arena> {
    while let Expression::Parenthesized(parenthesized) = expression {
        expression = parenthesized.expression;
    }

    expression
}

/// Determines whether the expression is `1`, `1.0`, `-1`, or `-1.0`.
pub(in crate::mutator) fn is_one_or_minus_one(expression: &Expression<'_>) -> bool {
    match unwrap_parenthesized(expression) {
        Expression::UnaryPrefix(unary) if matches!(unary.operator, UnaryPrefixOperator::Negation(_)) => {
            is_one(unwrap_parenthesized(unary.operand))
        }
        expression => is_one(expression),
    }
}

pub(in crate::mutator) fn is_one(expression: &Expression<'_>) -> bool {
    match expression {
        Expression::Literal(Literal::Integer(integer)) => integer.value == Some(1),
        Expression::Literal(Literal::Float(float)) => float.value.0 == 1.0,
        _ => false,
    }
}

/// Returns the value of `true` or `false`.
pub(in crate::mutator) fn get_boolean(expression: &Expression<'_>) -> Option<bool> {
    match expression {
        Expression::Literal(Literal::True(_)) => Some(true),
        Expression::Literal(Literal::False(_)) => Some(false),
        Expression::ConstantAccess(constant) => {
            let name = constant.name.value();

            if name.eq_ignore_ascii_case(b"\\true") {
                Some(true)
            } else if name.eq_ignore_ascii_case(b"\\false") {
                Some(false)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Returns the name of a variable, unless the name is dynamic.
pub(in crate::mutator) fn get_variable_name<'arena>(expression: &Expression<'arena>) -> Option<&'arena [u8]> {
    match unwrap_parenthesized(expression) {
        Expression::Variable(Variable::Direct(variable)) => Some(variable.name),
        _ => None,
    }
}

pub(in crate::mutator) fn is_negation(node: Option<Node<'_, '_>>) -> bool {
    matches!(node, Some(Node::UnaryPrefix(unary)) if unary.operator.is_not())
}

/// Determines whether the node is a comparison with `==`, `!=`, `===`, or `!==`.
pub(in crate::mutator) fn is_equality(node: Option<Node<'_, '_>>) -> bool {
    matches!(
        node,
        Some(Node::Binary(binary)) if binary.operator.is_equality() && !matches!(binary.operator, BinaryOperator::Spaceship(_))
    )
}

/// Determines whether the current node, an array element at `element`, is part of the target of an assignment.
pub(in crate::mutator) fn is_destructured(ctx: &MutationContext<'_, '_>, element: Span) -> bool {
    let mut current = element;

    for node in ctx.parents() {
        match node {
            Node::List(_) | Node::ForeachValueTarget(_) => return true,
            Node::Array(_) | Node::ValueArrayElement(_) => {}
            Node::KeyValueArrayElement(element) if current.is_after(&element.double_arrow) => {}
            Node::ForeachKeyValueTarget(target) => return current.is_after(&target.double_arrow),
            Node::Assignment(assignment) => return current.is_before(&assignment.operator.span()),
            _ => return false,
        }

        current = node.span();
    }

    false
}

/// Determines whether the expression is a constant, `true`, `false`, or `null`.
pub(in crate::mutator) fn is_constant(expression: &Expression<'_>) -> bool {
    matches!(
        unwrap_parenthesized(expression),
        Expression::ConstantAccess(_)
            | Expression::Literal(Literal::True(_) | Literal::False(_) | Literal::Null(_))
            | Expression::Access(Access::ClassConstant(_))
    )
}

pub(in crate::mutator) fn is_null(expression: &Expression<'_>) -> bool {
    match unwrap_parenthesized(expression) {
        Expression::Literal(Literal::Null(_)) => true,
        Expression::ConstantAccess(constant) => constant.name.value().eq_ignore_ascii_case(b"\\null"),
        _ => false,
    }
}

/// Returns the statements that a `break` or `continue` at the current node can leave, from the innermost one.
pub(in crate::mutator) fn get_enclosing_loops<'ctx, 'arena>(
    ctx: &MutationContext<'ctx, 'arena>,
) -> impl Iterator<Item = Node<'ctx, 'arena>> {
    ctx.parents().take_while(|node| !is_function_like(node)).filter(|node| {
        matches!(node, Node::DoWhile(_) | Node::For(_) | Node::Foreach(_) | Node::While(_) | Node::Switch(_))
    })
}

/// Determines whether the current node, a statement, is the whole body of its parent, without braces around it.
pub(in crate::mutator) fn is_unbraced_body(ctx: &MutationContext<'_, '_>) -> bool {
    matches!(
        ctx.get_parent(),
        Some(
            Node::DeclareBody(_)
                | Node::DoWhile(_)
                | Node::ForBody(_)
                | Node::ForeachBody(_)
                | Node::IfStatementBody(_)
                | Node::IfStatementBodyElseClause(_)
                | Node::IfStatementBodyElseIfClause(_)
                | Node::WhileBody(_)
        )
    )
}

/// Returns the range to delete to remove an element, and a comma next to it, from a list.
pub(in crate::mutator) fn get_removal_span<T>(elements: &TokenSeparatedSequence<'_, T>, index: usize) -> Option<Span>
where
    T: HasSpan,
{
    let span = elements.get(index)?.span();
    if let Some(next) = elements.get(index + 1) {
        return Some(span.to_end(next.span().start));
    }

    if let Some(previous) = index.checked_sub(1).and_then(|index| elements.get(index)) {
        return Some(span.from_start(previous.span().end));
    }

    Some(elements.get_trailing_token().map_or(span, |comma| span.join(comma.span_for(span.file_id))))
}

/// Returns the declared type of the value that a `return` at the current node returns.
pub(in crate::mutator) fn get_return_hint<'ctx, 'arena>(
    ctx: &MutationContext<'ctx, 'arena>,
) -> Option<&'ctx Hint<'arena>> {
    let mut parents = ctx.parents().skip_while(|node| !is_function_like(node));

    let return_type_hint = match parents.next()? {
        Node::Function(function) => &function.return_type_hint,
        Node::Method(method) => &method.return_type_hint,
        Node::Closure(closure) => &closure.return_type_hint,
        Node::PropertyHook(hook) if hook.name.value.eq_ignore_ascii_case(b"get") => {
            return parents
                .find_map(|node| match node {
                    Node::HookedProperty(property) => Some(property.hint.as_ref()),
                    Node::FunctionLikeParameter(parameter) => Some(parameter.hint.as_ref()),
                    _ => None,
                })
                .flatten();
        }
        _ => return None,
    };

    return_type_hint.as_ref().map(|return_type_hint| &return_type_hint.hint)
}

/// Returns the value of the argument at `position`, or of the one with the name of its parameter.
pub(in crate::mutator) fn get_argument<'arena>(
    arguments: &ArgumentList<'arena>,
    position: usize,
    name: &str,
) -> Option<&'arena Expression<'arena>> {
    let positional = arguments.arguments.iter().take_while(|argument| argument.is_positional()).nth(position);

    match positional {
        Some(Argument::Positional(argument)) => argument.ellipsis.is_none().then_some(argument.value),
        _ => arguments.arguments.iter().find_map(|argument| match argument {
            Argument::Named(argument) if argument.name.value == name.as_bytes() => Some(argument.value),
            _ => None,
        }),
    }
}

/// Replaces a call with one to the global function `name`.
///
/// `parameters` has the name of each parameter in the old function and in the new one. An argument for any other
/// parameter is removed.
pub(in crate::mutator) fn propose_function(
    ctx: &mut MutationContext<'_, '_>,
    call: &FunctionCall<'_>,
    name: &str,
    parameters: &[(&str, &str)],
) {
    let arguments = &call.argument_list.arguments;
    let mut texts: Vec<Cow<'_, [u8]>> = Vec::with_capacity(arguments.len());
    let mut is_changed = false;

    for (index, argument) in arguments.iter().enumerate() {
        let text = match argument {
            Argument::Positional(_) if index < parameters.len() => Some(Cow::Borrowed(ctx.get_text(argument.span()))),
            Argument::Positional(_) => None,
            Argument::Named(named) => {
                parameters.iter().find(|(old, _)| old.as_bytes() == named.name.value).map(|(old, new)| {
                    if old == new {
                        Cow::Borrowed(ctx.get_text(argument.span()))
                    } else {
                        is_changed = true;

                        Cow::Owned([new.as_bytes(), b": ", ctx.get_text(named.value.span())].concat())
                    }
                })
            }
        };

        match text {
            Some(text) => texts.push(text),
            None => is_changed = true,
        }
    }

    if texts.is_empty() {
        return;
    }

    let mut edits = vec![ctx.replace_token(call.function.span(), &[b"\\", name.as_bytes()].concat())];
    if is_changed && let (Some(first), Some(last)) = (arguments.first(), arguments.last()) {
        edits.push(TextEdit::replace(first.span().join(last.span()), texts.join(b", ".as_slice())));
    }

    ctx.propose_edits(edits);
}

/// Returns the name of the class or the enum around the current node. A trait does not know its class.
pub(in crate::mutator) fn get_enclosing_class(ctx: &MutationContext<'_, '_>) -> Option<Word> {
    let name = ctx.parents().find_map(|node| match node {
        Node::Class(class) => Some(Some(&class.name)),
        Node::Enum(r#enum) => Some(Some(&r#enum.name)),
        Node::AnonymousClass(_) | Node::Interface(_) | Node::Trait(_) => Some(None),
        _ => None,
    })??;

    ctx.resolved_names.resolve(&name.span).map(Word::new)
}

/// Returns the type that the analyzer gives to an expression.
pub(crate) fn get_type(ctx: &MutationContext<'_, '_>, expression: &Expression<'_>) -> Option<Type> {
    ctx.facts.get_type(unwrap_parenthesized(expression).span())
}

/// Returns the value of a literal.
pub(in crate::mutator) fn get_literal_value(expression: &Expression<'_>) -> Option<Kind> {
    let expression = unwrap_parenthesized(expression);
    if is_null(expression) {
        return Some(Kind::Null);
    }

    if let Some(value) = get_boolean(expression) {
        return Some(if value { Kind::True } else { Kind::False });
    }

    match expression {
        Expression::Literal(Literal::Integer(integer)) => {
            let value = i64::try_from(integer.value?).ok()?;

            Some(Kind::Integer(value, value))
        }
        Expression::Literal(Literal::Float(float)) => Some(Kind::Float(Some(float.value.0))),
        Expression::Literal(Literal::String(string)) => Some(Kind::text(string.value?)),
        Expression::Array(array) if array.elements.is_empty() => Some(Kind::EMPTY_ARRAY),
        Expression::LegacyArray(array) if array.elements.is_empty() => Some(Kind::EMPTY_ARRAY),
        _ => None,
    }
}

/// Determines whether the code around the current node, at `span`, only asks if its value is true or false.
pub(in crate::mutator) fn is_condition(ctx: &MutationContext<'_, '_>, span: Span) -> bool {
    match ctx.get_parent() {
        Some(
            Node::DoWhile(_)
            | Node::EmptyConstruct(_)
            | Node::If(_)
            | Node::IfColonDelimitedBodyElseIfClause(_)
            | Node::IfStatementBodyElseIfClause(_)
            | Node::While(_),
        ) => true,
        Some(Node::Binary(parent)) => parent.operator.is_logical(),
        Some(Node::Conditional(parent)) => parent.then.is_some() && span.is_before(&parent.question_mark),
        Some(Node::For(parent)) => {
            parent.conditions.last().is_some_and(|condition| condition.span().contains(&span.start))
        }
        Some(Node::UnaryPrefix(parent)) => matches!(
            parent.operator,
            UnaryPrefixOperator::BoolCast(..) | UnaryPrefixOperator::BooleanCast(..) | UnaryPrefixOperator::Not(_)
        ),
        _ => false,
    }
}
