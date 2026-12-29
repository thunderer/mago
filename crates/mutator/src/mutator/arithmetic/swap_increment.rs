use indoc::indoc;

use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_syntax::cst::UnaryPostfixOperator;
use mago_syntax::cst::UnaryPrefixOperator;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;

#[derive(Debug, Clone, Copy)]
pub struct SwapIncrement;

impl Mutator for SwapIncrement {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "swap-increment",
            category: MutatorCategory::Arithmetic,
            description: indoc! {"
                Replaces `++` with `--`, and `--` with `++`, in front of a variable and after it.

                The mutator leaves out the step of a `for` loop that has a condition. With the opposite step, the
                loop does not get to its end, so the mutant only costs time.
            "},
            original_example: indoc! {"
                <?php

                function count_words(array $lines): int
                {
                    $count = 0;
                    foreach ($lines as $line) {
                        foreach (explode(' ', $line) as $word) {
                            $count++;
                        }
                    }

                    return $count;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function count_words(array $lines): int
                {
                    $count = 0;
                    foreach ($lines as $line) {
                        foreach (explode(' ', $line) as $word) {
                            $count--;
                        }
                    }

                    return $count;
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::UnaryPrefix, NodeKind::UnaryPostfix]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let (operator, replacement): (_, &[u8]) = match node {
            Node::UnaryPrefix(unary) => match unary.operator {
                UnaryPrefixOperator::PreIncrement(span) => (span, b"--"),
                UnaryPrefixOperator::PreDecrement(span) => (span, b"++"),
                _ => return,
            },
            Node::UnaryPostfix(unary) => match unary.operator {
                UnaryPostfixOperator::PostIncrement(span) => (span, b"--"),
                UnaryPostfixOperator::PostDecrement(span) => (span, b"++"),
            },
            _ => return,
        };

        if !is_loop_step(ctx, node.span()) {
            ctx.propose_operator(operator, replacement);
        }
    }
}

/// Determines whether the expression at `span` is a step of a `for` loop that has a condition.
fn is_loop_step(ctx: &MutationContext<'_, '_>, span: Span) -> bool {
    let Some(Node::For(r#for)) = ctx.get_parent() else {
        return false;
    };

    !r#for.conditions.is_empty() && r#for.increments.iter().any(|step| step.span() == span)
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "swap-increment";

    #[test]
    fn the_step_goes_the_other_way() {
        assert_mutants(CODE, "$a->b++;", &["$a->b--;"]);
        assert_mutants(CODE, "$a->b--;", &["$a->b++;"]);
        assert_mutants(CODE, "f(++$a);", &["f(--$a);"]);
        assert_mutants(CODE, "f(--$a->b);", &["f(++$a->b);"]);
    }

    #[test]
    fn the_new_operator_does_not_join_the_next_token() {
        assert_mutants(CODE, "$a = $b++ + $c;", &["$a = $b-- + $c;"]);
        assert_mutants(CODE, "$a = $b-++$c;", &["$a = $b- --$c;"]);
        assert_mutants(CODE, "$a = $b+--$c;", &["$a = $b+ ++$c;"]);
        assert_mutants(CODE, "$a = $b - --$c;", &["$a = $b - ++$c;"]);
    }

    #[test]
    fn the_step_of_a_loop_with_a_condition_has_no_mutant() {
        assert_mutants(CODE, "for ($a = 0; $a < 9; $a++) { f(); }", &[]);
        assert_mutants(CODE, "for ($a = 9, $b = 0; $a > 0; --$a, $b++) { f(); }", &[]);
    }

    #[test]
    fn other_parts_of_a_loop_have_mutants() {
        assert_mutants(CODE, "for (;; $a++) { f(); }", &["for (;; $a--) { f(); }"]);
        assert_mutants(CODE, "for ($a = $b++; $a < 9;) { f(); }", &["for ($a = $b--; $a < 9;) { f(); }"]);
        assert_mutants(CODE, "for ($a = 0; $a < 9; $a += 2) { $b++; }", &["for ($a = 0; $a < 9; $a += 2) { $b--; }"]);
    }
}
