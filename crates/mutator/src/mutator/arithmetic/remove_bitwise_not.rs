use indoc::indoc;

use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_syntax::cst::UnaryPrefixOperator;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;

#[derive(Debug, Clone, Copy)]
pub struct RemoveBitwiseNot;

impl Mutator for RemoveBitwiseNot {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-bitwise-not",
            category: MutatorCategory::Arithmetic,
            description: indoc! {"
                Removes `~` in front of an expression, so that the bits are not inverted.
            "},
            original_example: indoc! {"
                <?php

                function remove_flag(int $flags, int $flag): int
                {
                    return $flags & ~$flag;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function remove_flag(int $flags, int $flag): int
                {
                    return $flags & $flag;
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::UnaryPrefix]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        if let Node::UnaryPrefix(unary) = node
            && matches!(unary.operator, UnaryPrefixOperator::BitwiseNot(_))
        {
            ctx.propose_operand(unary);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "remove-bitwise-not";

    #[test]
    fn the_operand_stays() {
        assert_mutants(CODE, "$a = $b & ~$c;", &["$a = $b & $c;"]);
        assert_mutants(CODE, "$a = ~($b | $c);", &["$a = ($b | $c);"]);
        assert_mutants(CODE, "$a = ~~$b;", &["$a = ~$b;", "$a = ~$b;"]);
    }

    #[test]
    fn the_operand_does_not_join_the_token_before() {
        assert_mutants(CODE, "$a = $b-~-$c;", &["$a = $b- -$c;"]);
    }

    #[test]
    fn other_prefix_operators_have_no_mutant() {
        assert_mutants(CODE, "$a = !$b; $a = -$b; $a = @$b;", &[]);
    }
}
