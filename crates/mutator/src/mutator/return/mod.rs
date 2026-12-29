use mago_syntax::cst::Node;

use crate::generator::is_function_like;

pub mod remove_return;
pub mod replace_returned_value_with_null;

pub use remove_return::*;
pub use replace_returned_value_with_null::*;

pub(in crate::mutator) const fn returns_reference(function: Node<'_, '_>) -> bool {
    match function {
        Node::Function(function) => function.ampersand.is_some(),
        Node::Method(method) => method.ampersand.is_some(),
        Node::Closure(closure) => closure.ampersand.is_some(),
        Node::PropertyHook(hook) => hook.ampersand.is_some(),
        _ => false,
    }
}

/// Determines whether a function is a generator, which returns an object and not the value of `return`.
pub(in crate::mutator) fn has_yield(function: Node<'_, '_>) -> bool {
    let mut is_generator = false;
    function.visit_children(|child| {
        is_generator =
            is_generator || matches!(child, Node::Yield(_)) || (!is_function_like(&child) && has_yield(child));
    });

    is_generator
}
