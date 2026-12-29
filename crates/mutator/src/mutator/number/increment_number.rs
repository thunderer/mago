use indoc::indoc;

use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::number::propose_shifted_number;

#[derive(Debug, Clone, Copy)]
pub struct IncrementNumber;

impl Mutator for IncrementNumber {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "increment-number",
            category: MutatorCategory::Number,
            description: indoc! {"
                Adds one to a number.

                A test that passes with the next number does not check the value that the code depends on: a limit, an
                offset, a default, or a factor.

                The mutator leaves out the number that gives the same code as a change of `>` to `>=`, or of `<` to `<=`,
                if the analyzer knows that the other side of the comparison is an integer.
            "},
            original_example: indoc! {"
                <?php

                function get_page_count(int $items): int
                {
                    return intdiv($items + 9, 10);
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_page_count(int $items): int
                {
                    return intdiv($items + 10, 10);
                }
            "},
            needs_facts: true,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::LiteralInteger, NodeKind::LiteralFloat, NodeKind::UnaryPrefix]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        propose_shifted_number(ctx, node, 1);
    }
}
