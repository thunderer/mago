use indoc::indoc;

use mago_syntax::cst::AssignmentOperator;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::generator::is_function_like;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::condition::get_choice;

#[derive(Debug, Clone, Copy)]
pub struct SwapTernaryBranches;

impl Mutator for SwapTernaryBranches {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "swap-ternary-branches",
            category: MutatorCategory::Condition,
            description: indoc! {"
                Swaps the two values of a ternary: `$a ? $b : $c` becomes `$a ? $c : $b`.

                In the short form `$a ?: $b`, the condition is also the first value, so the mutant is `$a ? $b : $a`.
                This mutant can run the condition twice. The mutator leaves out a short form whose condition changes
                something each time it runs, such as `$a++`.

                The mutator also leaves out a ternary with two equal values.
            "},
            original_example: indoc! {"
                <?php

                function get_label(bool $is_open): string
                {
                    return $is_open ? 'open' : 'closed';
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_label(bool $is_open): string
                {
                    return $is_open ? 'closed' : 'open';
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::Conditional]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let Node::Conditional(conditional) = node else {
            return;
        };

        let is_same = get_choice(ctx, node).is_some_and(|choice| choice.is_same);
        let is_repeatable = conditional.then.is_some() || !has_lasting_effect(Node::Expression(conditional.condition));

        if !is_same && is_repeatable {
            ctx.propose_swapped_values(conditional);
        }
    }
}

/// Determines whether the code of a node changes something each time it runs, apart from what its calls do.
fn has_lasting_effect(node: Node<'_, '_>) -> bool {
    match node {
        Node::ArrayAppend(_) | Node::UnaryPostfix(_) | Node::Yield(_) => return true,
        Node::Assignment(assignment) if !matches!(assignment.operator, AssignmentOperator::Assign(_)) => return true,
        Node::UnaryPrefix(unary) if unary.operator.is_increment_or_decrement() => return true,
        node if is_function_like(&node) => return false,
        _ => {}
    }

    let mut has_effect = false;
    node.visit_children(|child| has_effect = has_effect || has_lasting_effect(child));

    has_effect
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "swap-ternary-branches";

    #[test]
    fn the_values_change_places() {
        assert_mutants(CODE, "$a = $b ? $c : $d;", &["$a = $b ? $d : $c;"]);
        assert_mutants(CODE, "return $a?1:2;", &["return $a?2:1;"]);
    }

    #[test]
    fn the_condition_of_the_short_form_is_its_first_value() {
        assert_mutants(CODE, "$a = $b ?: $c;", &["$a = $b ? $c : $b;"]);
        assert_mutants(CODE, "$a = f($b) ?: 'c';", &["$a = f($b) ? 'c' : f($b);"]);
    }

    #[test]
    fn a_short_form_that_cannot_run_its_condition_twice_has_no_mutant() {
        assert_mutants(CODE, "$a = $b++ ?: 1;", &[]);
        assert_mutants(CODE, "$a = f(--$b) ?: 1;", &[]);
        assert_mutants(CODE, "$a = ($b .= 'c') ?: 1;", &[]);
        assert_mutants(CODE, "function f() { return (yield 1) ?: 2; }", &[]);
        assert_mutants(CODE, "$a = $b++ ? 1 : 2;", &["$a = $b++ ? 2 : 1;"]);
        assert_mutants(CODE, "$a = ($b = f()) ?: 1;", &["$a = ($b = f()) ? 1 : ($b = f());"]);
    }

    #[test]
    fn two_equal_values_have_no_mutant() {
        assert_mutants(CODE, "$a = $b ? $c : $c; $a = $b ?: $b;", &[]);
    }

    #[test]
    fn the_values_keep_their_grouping() {
        assert_mutants(CODE, "$a = $b ? $c = 1 : $d;", &["$a = $b ? $d : ($c = 1);"]);
        assert_mutants(
            CODE,
            "$a = $b ? ($c ? 1 : 2) : 3;",
            &["$a = $b ? 3 : ($c ? 1 : 2);", "$a = $b ? ($c ? 2 : 1) : 3;"],
        );
    }
}
