use indoc::indoc;

use mago_syntax::cst::BinaryOperator;
use mago_syntax::cst::Keyword;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;

#[derive(Debug, Clone, Copy)]
pub struct SwapLogicalOperator;

impl Mutator for SwapLogicalOperator {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "swap-logical-operator",
            category: MutatorCategory::Logic,
            description: indoc! {"
                Replaces a logical operator with another one.

                `&&` and `||` take the place of each other, and so do `and` and `or`. A test notices the change only if
                it has a case in which one operand is true and the other one is false.

                In a chain of one operator, the new operator joins only the two operands next to it. `$a || $b || $c`
                becomes `$a && $b || $c` and `$a || $b && $c`. `$a && $b && $c` becomes `($a || $b) && $c` and
                `$a && ($b || $c)`. The tests then need a case for each operand of the chain.

                `xor` becomes `or`, and not `and`. `xor` and `or` differ only if both operands are true, and this is
                the case that `xor` is for. A test that has this case also notices `and`.
            "},
            original_example: indoc! {"
                <?php

                function can_edit(bool $is_author, bool $is_locked): bool
                {
                    return $is_author && !$is_locked;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function can_edit(bool $is_author, bool $is_locked): bool
                {
                    return $is_author || !$is_locked;
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::Binary]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let Node::Binary(binary) = node else {
            return;
        };

        let replacement = match binary.operator {
            BinaryOperator::And(span) => BinaryOperator::Or(span),
            BinaryOperator::Or(span) => BinaryOperator::And(span),
            BinaryOperator::LowAnd(keyword) | BinaryOperator::LowXor(keyword) => {
                BinaryOperator::LowOr(Keyword { span: keyword.span, value: b"or" })
            }
            BinaryOperator::LowOr(keyword) => BinaryOperator::LowAnd(Keyword { span: keyword.span, value: b"and" }),
            _ => return,
        };

        ctx.propose_logical_operator(binary, replacement);
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "swap-logical-operator";

    #[test]
    fn each_operator_has_one_replacement() {
        assert_mutants(CODE, "return $a && $b;", &["return $a || $b;"]);
        assert_mutants(CODE, "return $a || $b;", &["return $a && $b;"]);
        assert_mutants(CODE, "return $a and $b;", &["return $a or $b;"]);
        assert_mutants(CODE, "return $a or $b;", &["return $a and $b;"]);
        assert_mutants(CODE, "return $a xor $b;", &["return $a or $b;"]);
    }

    #[test]
    fn the_operator_in_a_chain_joins_the_two_operands_next_to_it() {
        assert_mutants(CODE, "return $a || $b || $c;", &["return $a && $b || $c;", "return $a || $b && $c;"]);
        assert_mutants(CODE, "return $a && $b && $c;", &["return ($a || $b) && $c;", "return $a && ($b || $c);"]);
        assert_mutants(CODE, "return $a and $b and $c;", &["return ($a or $b) and $c;", "return $a and ($b or $c);"]);
        assert_mutants(
            CODE,
            "return $a or $b xor $c or $d;",
            &["return $a and ($b xor $c) or $d;", "return $a or ($b or $c) or $d;", "return $a or ($b xor $c) and $d;"],
        );
        assert_mutants(CODE, "return ($a || $b) || $c;", &["return ($a && $b) || $c;", "return ($a || $b) && $c;"]);
        assert_mutants(CODE, "return $a xor $b xor $c;", &["return ($a or $b) xor $c;", "return $a xor $b or $c;"]);
    }

    #[test]
    fn the_other_operands_keep_their_grouping() {
        assert_mutants(CODE, "return $a || $b && $c;", &["return $a && ($b && $c);", "return $a || ($b || $c);"]);
        assert_mutants(CODE, "$a = $b and $c;", &["$a = $b or $c;"]);
        assert_mutants(CODE, "return $a or $b xor $c;", &["return $a and ($b xor $c);", "return $a or ($b or $c);"]);
    }

    #[test]
    fn bitwise_operators_have_no_mutant() {
        assert_mutants(CODE, "return $a & $b | $c ^ $d;", &[]);
    }
}
