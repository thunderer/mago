use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::utils::propose_function;

const FUNCTIONS: [&str; 3] = ["ceil", "floor", "round"];

#[derive(Debug, Clone, Copy)]
pub struct SwapRoundingFunction;

impl Mutator for SwapRoundingFunction {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "swap-rounding-function",
            category: MutatorCategory::Arithmetic,
            description: indoc! {"
                Replaces `ceil()`, `floor()`, or `round()` with each of the other two.

                The three functions give the same result for a whole number, and different results between two whole
                numbers. A test with only whole numbers does not see the difference.

                The new call gets only the number, because `ceil()` and `floor()` take no precision.
            "},
            original_example: indoc! {"
                <?php

                function get_page_count(int $items, int $size): int
                {
                    return (int) ceil($items / $size);
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_page_count(int $items, int $size): int
                {
                    return (int) \\floor($items / $size);
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::FunctionCall, NodeKind::FunctionPartialApplication]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let function = match node {
            Node::FunctionCall(call) => call.function,
            Node::FunctionPartialApplication(call) if call.argument_list.is_first_class_callable() => call.function,
            _ => return,
        };

        if !ctx.is_function_named(function, &FUNCTIONS) {
            return;
        }

        for name in FUNCTIONS {
            if ctx.is_function_named(function, &[name]) {
                continue;
            }

            if let Node::FunctionCall(call) = node {
                propose_function(ctx, call, name, &[("num", "num")]);
            } else {
                ctx.propose_operator(function.span(), &[b"\\", name.as_bytes()].concat());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "swap-rounding-function";

    #[test]
    fn each_function_becomes_the_other_two() {
        assert_mutants(CODE, "f(ceil($a));", &["f(\\floor($a));", "f(\\round($a));"]);
        assert_mutants(CODE, "f(floor($a));", &["f(\\ceil($a));", "f(\\round($a));"]);
        assert_mutants(CODE, "f(\\round($a));", &["f(\\ceil($a));", "f(\\floor($a));"]);
    }

    #[test]
    fn the_new_call_gets_only_the_number() {
        assert_mutants(CODE, "$a = round($b, 2);", &["$a = \\ceil($b);", "$a = \\floor($b);"]);
        assert_mutants(
            CODE,
            "$a = round(precision: 2, num: $b);",
            &["$a = \\ceil(num: $b);", "$a = \\floor(num: $b);"],
        );
    }

    #[test]
    fn a_reference_to_the_function_changes_too() {
        assert_mutants(
            CODE,
            "$a = array_map(floor(...), $b);",
            &["$a = array_map(\\ceil(...), $b);", "$a = array_map(\\round(...), $b);"],
        );
    }

    #[test]
    fn other_callables_have_no_mutant() {
        assert_mutants(CODE, "$a = $b->round($c); $a = A::floor($c); $a = intdiv($b, $c); $a = round(?);", &[]);
    }
}
