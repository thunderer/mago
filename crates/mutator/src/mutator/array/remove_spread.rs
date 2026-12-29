use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;

#[derive(Debug, Clone, Copy)]
pub struct RemoveSpread;

impl Mutator for RemoveSpread {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-spread",
            category: MutatorCategory::Array,
            description: indoc! {"
                Removes `...` from an item of an array.

                The array then has the whole value as one item, and not the items of the value. The result is always
                different, also for an empty value, so a test that checks the array fails.

                The mutator does not change `...` in the arguments of a call.
            "},
            original_example: indoc! {"
                <?php

                function add_admin(array $roles): array
                {
                    return [...$roles, 'admin'];
                }
            "},
            mutated_example: indoc! {"
                <?php

                function add_admin(array $roles): array
                {
                    return [$roles, 'admin'];
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::VariadicArrayElement]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        if let Node::VariadicArrayElement(element) = node {
            ctx.propose_operator(element.ellipsis.to_end(element.value.span().start), b"");
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "remove-spread";

    #[test]
    fn the_value_becomes_one_item() {
        assert_mutants(CODE, "f([1, ... $a ?: $b]);", &["f([1, $a ?: $b]);"]);
    }

    #[test]
    fn a_spread_argument_is_ignored() {
        assert_mutants(CODE, "f(...$a);", &[]);
    }
}
