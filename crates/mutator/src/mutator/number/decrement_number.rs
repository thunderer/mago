use indoc::indoc;

use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::number::propose_shifted_number;

#[derive(Debug, Clone, Copy)]
pub struct DecrementNumber;

impl Mutator for DecrementNumber {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "decrement-number",
            category: MutatorCategory::Number,
            description: indoc! {"
                Subtracts one from a number.

                A test that passes with the previous number does not check the value that the code depends on: a limit,
                an offset, a default, or a factor.

                The mutator leaves out the number that gives the same code as a change of `>` to `>=`, or of `<` to `<=`,
                if the analyzer knows that the other side of the comparison is an integer.
            "},
            original_example: indoc! {"
                <?php

                function is_adult(int $age): bool
                {
                    return $age >= 18;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function is_adult(int $age): bool
                {
                    return $age >= 17;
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
        propose_shifted_number(ctx, node, -1);
    }
}
