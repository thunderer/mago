use mago_names::ResolvedNames;
use mago_syntax::cst::Node;

/// Returns the name of the innermost function-like that encloses a node with the given ancestors.
pub(crate) fn enclosing_symbol(names: &ResolvedNames<'_>, ancestors: &[Node<'_, '_>]) -> Option<String> {
    ancestors.iter().enumerate().rev().find_map(|(index, node)| {
        let outer = &ancestors[..index];

        match node {
            Node::Closure(_) | Node::ArrowFunction(_) => Some(match enclosing_symbol(names, outer) {
                Some(symbol) => format!("{symbol}::{{closure}}"),
                None => "{closure}".to_string(),
            }),
            node => declared_symbol(names, *node, outer),
        }
    })
}

/// Returns the name of the function-like that a node declares.
fn declared_symbol(names: &ResolvedNames<'_>, node: Node<'_, '_>, ancestors: &[Node<'_, '_>]) -> Option<String> {
    match node {
        Node::Function(function) => Some(to_string(names.resolve(&function.name.span).unwrap_or(function.name.value))),
        Node::Method(method) => Some(format!("{}::{}", class_name(names, ancestors), to_string(method.name.value))),
        Node::PropertyHook(hook) => Some(format!(
            "{}::{}::{}",
            class_name(names, ancestors),
            property_name(ancestors),
            to_string(hook.name.value)
        )),
        _ => None,
    }
}

fn class_name(names: &ResolvedNames<'_>, ancestors: &[Node<'_, '_>]) -> String {
    ancestors
        .iter()
        .rev()
        .find_map(|node| {
            let name = match node {
                Node::Class(class) => &class.name,
                Node::Trait(r#trait) => &r#trait.name,
                Node::Enum(r#enum) => &r#enum.name,
                Node::Interface(interface) => &interface.name,
                Node::AnonymousClass(_) => return Some("class@anonymous".to_string()),
                _ => return None,
            };

            Some(to_string(names.resolve(&name.span).unwrap_or(name.value)))
        })
        .unwrap_or_default()
}

fn property_name(ancestors: &[Node<'_, '_>]) -> String {
    ancestors
        .iter()
        .rev()
        .find_map(|node| match node {
            Node::HookedProperty(property) => Some(to_string(property.item.variable().name)),
            Node::FunctionLikeParameter(parameter) => Some(to_string(parameter.variable.name)),
            _ => None,
        })
        .unwrap_or_default()
}

fn to_string(name: &[u8]) -> String {
    String::from_utf8_lossy(name).into_owned()
}
