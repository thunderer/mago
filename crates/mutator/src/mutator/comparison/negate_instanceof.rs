use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_syntax::token::Precedence;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::comparison::is_negated_by_parent;

#[derive(Debug, Clone, Copy)]
pub struct NegateInstanceof;

impl Mutator for NegateInstanceof {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "negate-instanceof",
            category: MutatorCategory::Comparison,
            description: indoc! {"
                Negates an `instanceof` check: `$a instanceof B` becomes `!($a instanceof B)`.

                A test that passes with the opposite result does not check what the code does with an object of the class,
                or with any other value.

                The mutator leaves out a check after `!`, and the condition of a ternary with two values. The opposite
                does the same there as the code without the `!`, or as the ternary with its values swapped.
            "},
            original_example: indoc! {"
                <?php

                function get_status(Throwable $error): int
                {
                    if ($error instanceof InvalidArgumentException) {
                        return 400;
                    }

                    return 500;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_status(Throwable $error): int
                {
                    if (!($error instanceof InvalidArgumentException)) {
                        return 400;
                    }

                    return 500;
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

        let span = binary.span();
        if binary.operator.is_instanceof() && !is_negated_by_parent(ctx, span) {
            let text = [b"!(".as_slice(), ctx.get_text(span), b")"].concat();

            ctx.propose_operation(span, &text, Precedence::Unary);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "negate-instanceof";

    #[test]
    fn a_check_becomes_its_opposite() {
        assert_mutants(CODE, "return $node instanceof Leaf;", &["return !($node instanceof Leaf);"]);
        assert_mutants(CODE, "f($node instanceof $class);", &["f(!($node instanceof $class));"]);
        assert_mutants(
            CODE,
            "return $a instanceof A && $b instanceof B;",
            &["return !($a instanceof A) && $b instanceof B;", "return $a instanceof A && !($b instanceof B);"],
        );
    }

    #[test]
    fn a_check_with_an_opposite_from_its_parent_has_no_mutant() {
        assert_mutants(CODE, "return !$node instanceof Leaf;", &[]);
        assert_mutants(CODE, "return !($node instanceof Leaf);", &[]);
        assert_mutants(CODE, "return $node instanceof Leaf ? f() : g();", &[]);
        assert_mutants(CODE, "return $node instanceof Leaf ?: g();", &["return !($node instanceof Leaf) ?: g();"]);
    }
}
