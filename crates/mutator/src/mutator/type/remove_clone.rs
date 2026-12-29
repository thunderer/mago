use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::utils::get_argument;

#[derive(Debug, Clone, Copy)]
pub struct RemoveClone;

impl Mutator for RemoveClone {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-clone",
            category: MutatorCategory::Type,
            description: indoc! {"
                Replaces `clone $object` with `$object`.

                The code then uses the object itself, so a later change of the copy also changes the original. A test
                that does not look at the original after the change does not see the difference.

                `clone($object, [...])` also becomes `$object`, without the new values of the properties.
            "},
            original_example: indoc! {"
                <?php

                function get_next_day(DateTime $date): DateTime
                {
                    $next = clone $date;

                    return $next->modify('+1 day');
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_next_day(DateTime $date): DateTime
                {
                    $next = $date;

                    return $next->modify('+1 day');
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::Clone, NodeKind::FunctionCall]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        match node {
            Node::Clone(clone) => ctx.propose_inner_expression(clone.span(), clone.object),
            Node::FunctionCall(call) if ctx.is_function_named(call.function, &["clone"]) => {
                if let Some(object) = get_argument(&call.argument_list, 0, "object") {
                    ctx.propose_inner_expression(call.span(), object);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "remove-clone";

    #[test]
    fn the_object_takes_the_place_of_its_copy() {
        assert_mutants(CODE, "$a = clone $b;", &["$a = $b;"]);
        assert_mutants(CODE, "return clone($a);", &["return ($a);"]);
        assert_mutants(CODE, "$a = (clone $b)->c();", &["$a = ($b)->c();"]);
    }

    #[test]
    fn a_copy_with_new_values_becomes_the_object() {
        assert_mutants(CODE, "return clone($a, ['b' => 1]);", &["return $a;"]);
        assert_mutants(CODE, "return clone(withProperties: ['b' => 1], object: $a);", &["return $a;"]);
        assert_mutants(CODE, "return clone($a ?? $b, $c)->d;", &["return ($a ?? $b)->d;"]);
    }

    #[test]
    fn a_call_without_a_known_object_has_no_mutant() {
        assert_mutants(CODE, "clone(...$a); $b = clone(...); $a->clone($b, []);", &[]);
    }
}
