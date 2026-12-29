use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::ArrayElement;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::utils::unwrap_parenthesized;

#[derive(Debug, Clone, Copy)]
pub struct UnwrapSpreadArray;

impl Mutator for UnwrapSpreadArray {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "unwrap-spread-array",
            category: MutatorCategory::Array,
            description: indoc! {"
                Replaces an array that has only a spread value, such as `[...$items]`, with the value.

                The spread gives new numbers to the integer keys, and makes an array from an iterator. Without it, the
                keys stay as they are, and an iterator stays an iterator. A test notices this if the value has gaps in
                its keys, or if it is an iterator.

                The mutator leaves out an array where the new numbers have no effect: one that is itself spread, and
                one whose value is a list that is written in place.
            "},
            original_example: indoc! {"
                <?php

                function get_active(array $users): array
                {
                    $active = array_filter($users, fn($user) => $user->active);

                    return [...$active];
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_active(array $users): array
                {
                    $active = array_filter($users, fn($user) => $user->active);

                    return $active;
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::Array, NodeKind::LegacyArray]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let elements = match node {
            Node::Array(array) => &array.elements,
            Node::LegacyArray(array) => &array.elements,
            _ => return,
        };

        if let [ArrayElement::Variadic(element)] = elements.as_slice()
            && !is_spread(ctx)
            && !is_list_literal(element.value)
        {
            ctx.propose_inner_expression(node.span(), element.value);
        }
    }
}

/// Determines whether the current node is the value of a spread, in an array or in the arguments of a call.
fn is_spread(ctx: &MutationContext<'_, '_>) -> bool {
    match ctx.get_parent() {
        Some(Node::VariadicArrayElement(_)) => true,
        Some(Node::PositionalArgument(argument)) => argument.ellipsis.is_some(),
        _ => false,
    }
}

/// Determines whether an expression is an array in the source code with no keys, so that PHP numbers its items.
fn is_list_literal(expression: &Expression<'_>) -> bool {
    let elements = match unwrap_parenthesized(expression) {
        Expression::Array(array) => &array.elements,
        Expression::LegacyArray(array) => &array.elements,
        _ => return false,
    };

    elements.iter().all(ArrayElement::is_value)
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "unwrap-spread-array";

    #[test]
    fn the_value_takes_the_place_of_the_array() {
        assert_mutants(CODE, "$a = [...$b];", &["$a = $b;"]);
        assert_mutants(CODE, "return[...$b];", &["return$b;"]);
        assert_mutants(CODE, "return array(...f());", &["return f();"]);
        assert_mutants(CODE, "$a = [...$b ?: $c] + $d;", &["$a = ($b ?: $c) + $d;"]);
    }

    #[test]
    fn an_array_with_other_items_is_ignored() {
        assert_mutants(CODE, "f([...$a, 1], [...$a, ...$b], [$a]);", &[]);
    }

    #[test]
    fn new_numbers_without_effect_are_ignored() {
        assert_mutants(CODE, "f(...[...$a]); $b = [1, ...[...$a]];", &[]);
        assert_mutants(CODE, "f([...[$a, $b]]);", &[]);
        assert_mutants(CODE, "f([...[2 => $a]]);", &["f([2 => $a]);"]);
    }
}
