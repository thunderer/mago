use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::array::is_unused;

#[derive(Debug, Clone, Copy)]
pub struct ReplaceArrayCheckWithTrue;

impl Mutator for ReplaceArrayCheckWithTrue {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "replace-array-check-with-true",
            category: MutatorCategory::Array,
            description: indoc! {"
                Replaces a call to `array_all()` or `array_any()` with `true`.

                The two functions tell whether the items of an array pass a check. The mutant acts as if they always
                do, so a test needs an array that does not pass.

                The mutator leaves out a call whose result is not used.
            "},
            original_example: indoc! {"
                <?php

                function is_paid(array $invoices): bool
                {
                    return array_all($invoices, fn($invoice) => $invoice->paid);
                }
            "},
            mutated_example: indoc! {"
                <?php

                function is_paid(array $invoices): bool
                {
                    return true;
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::FunctionCall]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        if let Node::FunctionCall(call) = node
            && ctx.is_function_named(call.function, &["array_all", "array_any"])
            && !is_unused(ctx)
        {
            ctx.propose_operator(call.span(), b"true");
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "replace-array-check-with-true";

    #[test]
    fn both_checks_become_true() {
        assert_mutants(CODE, "return array_all($a, $b);", &["return true;"]);
        assert_mutants(CODE, "if (!\\Array_Any($a, $b)) {}", &["if (!true) {}"]);
    }

    #[test]
    fn a_call_without_a_used_result_is_ignored() {
        assert_mutants(CODE, "array_any($a, $b);", &[]);
    }

    #[test]
    fn a_reference_to_the_function_is_ignored() {
        assert_mutants(CODE, "$a = array_any(...);", &[]);
    }
}
