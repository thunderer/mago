use indoc::indoc;

use mago_syntax::cst::AssignmentOperator;
use mago_syntax::cst::BinaryOperator;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;

#[derive(Debug, Clone, Copy)]
pub struct SwapBitwiseOperator;

impl Mutator for SwapBitwiseOperator {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "swap-bitwise-operator",
            category: MutatorCategory::Arithmetic,
            description: indoc! {"
                Replaces a bitwise operator with another one, also in a compound assignment such as `|=`.

                `&` and `|` take the place of each other, and so do `<<` and `>>`. `^` becomes `&`, and not `|`,
                because `^` and `|` give the same result for flags that have no bit in common.
            "},
            original_example: indoc! {"
                <?php

                function can_write(int $permissions): bool
                {
                    return ($permissions & 0b010) !== 0;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function can_write(int $permissions): bool
                {
                    return ($permissions | 0b010) !== 0;
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::Binary, NodeKind::Assignment]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        match node {
            Node::Binary(binary) => {
                let replacement = match binary.operator {
                    BinaryOperator::BitwiseAnd(span) => BinaryOperator::BitwiseOr(span),
                    BinaryOperator::BitwiseOr(span) | BinaryOperator::BitwiseXor(span) => {
                        BinaryOperator::BitwiseAnd(span)
                    }
                    BinaryOperator::LeftShift(span) => BinaryOperator::RightShift(span),
                    BinaryOperator::RightShift(span) => BinaryOperator::LeftShift(span),
                    _ => return,
                };

                ctx.propose_binary_operator(binary, replacement);
            }
            Node::Assignment(assignment) => {
                let (span, replacement): (_, &[u8]) = match assignment.operator {
                    AssignmentOperator::BitwiseAnd(span) => (span, b"|="),
                    AssignmentOperator::BitwiseOr(span) | AssignmentOperator::BitwiseXor(span) => (span, b"&="),
                    AssignmentOperator::LeftShift(span) => (span, b">>="),
                    AssignmentOperator::RightShift(span) => (span, b"<<="),
                    _ => return,
                };

                ctx.propose_operator(span, replacement);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "swap-bitwise-operator";

    #[test]
    fn each_operator_has_one_replacement() {
        assert_mutants(CODE, "f($a & $b);", &["f($a | $b);"]);
        assert_mutants(CODE, "f($a | $b);", &["f($a & $b);"]);
        assert_mutants(CODE, "f($a ^ $b);", &["f($a & $b);"]);
        assert_mutants(CODE, "f($a << $b);", &["f($a >> $b);"]);
        assert_mutants(CODE, "f($a >> $b);", &["f($a << $b);"]);
    }

    #[test]
    fn a_compound_assignment_changes_like_its_operator() {
        assert_mutants(CODE, "$a &= $b;", &["$a |= $b;"]);
        assert_mutants(CODE, "$a |= $b;", &["$a &= $b;"]);
        assert_mutants(CODE, "$a ^= $b;", &["$a &= $b;"]);
        assert_mutants(CODE, "$a <<= $b;", &["$a >>= $b;"]);
        assert_mutants(CODE, "$a >>= $b;", &["$a <<= $b;"]);
    }

    #[test]
    fn the_operands_keep_their_grouping() {
        assert_mutants(CODE, "$a = $b | $c & $d;", &["$a = $b & ($c & $d);", "$a = $b | ($c | $d);"]);
        assert_mutants(CODE, "$a = $b ^ $c | $d;", &["$a = ($b ^ $c) & $d;", "$a = $b & $c | $d;"]);
    }

    #[test]
    fn other_uses_of_the_same_signs_have_no_mutant() {
        assert_mutants(CODE, "function f(A|B $a, C&D $b, &$c) {} $a = $b && $c || $d; $a = &$b;", &[]);
        assert_mutants(CODE, "try { f(); } catch (A | B $e) { }", &[]);
    }
}
