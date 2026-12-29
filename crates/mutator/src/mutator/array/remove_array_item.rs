use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::utils::get_removal_span;
use crate::mutator::utils::is_destructured;

#[derive(Debug, Clone, Copy)]
pub struct RemoveArrayItem;

impl Mutator for RemoveArrayItem {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-array-item",
            category: MutatorCategory::Array,
            description: indoc! {"
                Removes the first item from an array in the source code.

                A test that passes without the item does not check the whole array.

                The mutator leaves out an array that is the target of an assignment, such as `[$a, $b] = $pair`,
                because its items are variables that get a value.
            "},
            original_example: indoc! {"
                <?php

                function get_headers(string $token): array
                {
                    return ['Accept' => 'application/json', 'Authorization' => $token];
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_headers(string $token): array
                {
                    return ['Authorization' => $token];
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

        if is_destructured(ctx, node.span()) {
            return;
        }

        if let Some(span) = get_removal_span(elements, 0) {
            ctx.propose(span, "");
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "remove-array-item";

    #[test]
    fn the_first_item_goes_with_its_comma() {
        assert_mutants(CODE, "f([$a, 'b' => $c, ...$d]);", &["f(['b' => $c, ...$d]);"]);
        assert_mutants(CODE, "f(array($a, $b));", &["f(array($b));"]);
        assert_mutants(CODE, "f([$a,]);", &["f([]);"]);
        assert_mutants(CODE, "f([]);", &[]);
    }

    #[test]
    fn only_the_value_of_an_assignment_changes() {
        assert_mutants(CODE, "[$a, [$b, $c]] = [$d, $e];", &["[$a, [$b, $c]] = [$e];"]);
        assert_mutants(CODE, "foreach ([$a, $b] as ['c' => $d]) {}", &["foreach ([$b] as ['c' => $d]) {}"]);
    }

    #[test]
    fn a_default_value_changes() {
        assert_mutants(CODE, "function f($a = [B, C]) {}", &["function f($a = [C]) {}"]);
    }
}
