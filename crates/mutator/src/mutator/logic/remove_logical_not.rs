use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::logic::is_negated_by_parent;
use crate::mutator::logic::is_value_unused;
use crate::mutator::utils::get_boolean;
use crate::mutator::utils::unwrap_parenthesized;

#[derive(Debug, Clone, Copy)]
pub struct RemoveLogicalNot;

impl Mutator for RemoveLogicalNot {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-logical-not",
            category: MutatorCategory::Logic,
            description: indoc! {"
                Removes `!` in front of an expression, so that a condition is true where it was false.

                `!!$a` gives one mutant, `!$a`, because it does not matter which `!` goes away.

                The mutator leaves out `!true` and `!false`, because a change of the boolean gives the same result. It
                also leaves out the condition of a ternary with two values, because a swap of the values does the same, and
                a `!` whose result no code uses.
            "},
            original_example: indoc! {"
                <?php

                function get_label(bool $is_active): string
                {
                    if (!$is_active) {
                        return 'inactive';
                    }

                    return 'active';
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_label(bool $is_active): string
                {
                    if ($is_active) {
                        return 'inactive';
                    }

                    return 'active';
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
            && unary.operator.is_not()
            && !is_negated_by_parent(ctx, unary.span())
            && get_boolean(unwrap_parenthesized(unary.operand)).is_none()
            && !is_value_unused(ctx, unary.span())
        {
            ctx.propose_operand(unary);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "remove-logical-not";

    #[test]
    fn the_operand_stays() {
        assert_mutants(CODE, "return!$a;", &["return$a;"]);
        assert_mutants(CODE, "return!f();", &["return f();"]);
        assert_mutants(CODE, "return !($a || $b) && $c;", &["return ($a || $b) && $c;"]);
        assert_mutants(CODE, "return !$a instanceof A;", &["return $a instanceof A;"]);
    }

    #[test]
    fn a_double_negation_has_one_mutant() {
        assert_mutants(CODE, "return !!$a;", &["return !$a;"]);
        assert_mutants(CODE, "return !(!$a);", &["return (!$a);"]);
    }

    #[test]
    fn a_negated_boolean_has_no_mutant() {
        assert_mutants(CODE, "return !true || !(false);", &[]);
    }

    #[test]
    fn the_condition_of_a_ternary_with_two_values_has_no_mutant() {
        assert_mutants(CODE, "return !$a ? 1 : 2;", &[]);
        assert_mutants(CODE, "return !$a ?: 2;", &["return $a ?: 2;"]);
        assert_mutants(CODE, "return $a ? !$b : 2;", &["return $a ? $b : 2;"]);
    }

    #[test]
    fn an_unused_negation_has_no_mutant() {
        assert_mutants(CODE, "!f(); $a && !f();", &[]);
        assert_mutants(CODE, "!$a && f();", &["$a && f();"]);
    }

    #[test]
    fn other_prefix_operators_have_no_mutant() {
        assert_mutants(CODE, "return -$a . ~$b . @$c;", &[]);
    }
}
