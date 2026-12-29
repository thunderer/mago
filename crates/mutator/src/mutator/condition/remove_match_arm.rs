use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Expression;
use mago_syntax::cst::MatchArm;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_syntax::cst::TokenSeparatedSequence;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::condition::is_fixed_value;
use crate::mutator::utils::get_removal_span;

#[derive(Debug, Clone, Copy)]
pub struct RemoveMatchArm;

impl Mutator for RemoveMatchArm {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-match-arm",
            category: MutatorCategory::Condition,
            description: indoc! {"
                Removes an arm of a `match`. From an arm with several conditions, it removes one condition at a time.

                A value that needs the arm then gets the result of the `default` arm, or an `UnhandledMatchError` if
                there is no such arm.

                The mutator leaves out an arm with the same result as the `default` arm, and the only arm of a
                `match`, because a `match` without arms always fails.
            "},
            original_example: indoc! {"
                <?php

                function get_color(string $level): string
                {
                    return match ($level) {
                        'error' => 'red',
                        'warning' => 'yellow',
                        default => 'white',
                    };
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_color(string $level): string
                {
                    return match ($level) {
                        'warning' => 'yellow',
                        default => 'white',
                    };
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::MatchArm]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let (Node::MatchArm(arm), Some(Node::Match(r#match))) = (node, ctx.get_parent()) else {
            return;
        };

        let arms = &r#match.arms;
        let Some(index) = arms.iter().position(|other| std::ptr::eq(other, arm)) else {
            return;
        };

        match arm {
            MatchArm::Expression(expression) if expression.conditions.len() > 1 => {
                for (position, condition) in expression.conditions.iter().enumerate() {
                    if !has_same_result_without(ctx, arms.as_slice(), index, condition) {
                        propose_removal(ctx, &expression.conditions, position);
                    }
                }
            }
            MatchArm::Expression(expression)
                if expression
                    .conditions
                    .first()
                    .is_some_and(|condition| has_same_result_without(ctx, arms.as_slice(), index, condition)) => {}
            _ if arms.len() > 1 => propose_removal(ctx, arms, index),
            _ => {}
        }
    }
}

/// Determines whether a value that `condition`, of the arm at `index`, matches gets the same result without it.
///
/// The value then gets to the `default` arm. A later arm can match the value too, unless both have fixed values.
fn has_same_result_without(
    ctx: &MutationContext<'_, '_>,
    arms: &[MatchArm<'_>],
    index: usize,
    condition: &Expression<'_>,
) -> bool {
    let result = ctx.get_text(arms[index].expression().span());
    let has_same_result = |arm: &MatchArm<'_>| ctx.get_text(arm.expression().span()) == result;

    arms.iter().any(|arm| arm.is_default() && has_same_result(arm))
        && arms[index + 1..].iter().all(|arm| match arm {
            MatchArm::Expression(later) if !has_same_result(arm) => {
                is_fixed_value(condition) && later.conditions.iter().all(|condition| is_fixed_value(condition))
            }
            _ => true,
        })
}

fn propose_removal<T>(ctx: &mut MutationContext<'_, '_>, elements: &TokenSeparatedSequence<'_, T>, index: usize)
where
    T: HasSpan,
{
    if let Some(span) = get_removal_span(elements, index) {
        ctx.propose(span, "");
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "remove-match-arm";

    #[test]
    fn each_arm_goes_away_with_its_comma() {
        assert_mutants(
            CODE,
            "$a = match ($b) { 1 => 'c', 2 => 'd', default => 'e' };",
            &[
                "$a = match ($b) { 2 => 'd', default => 'e' };",
                "$a = match ($b) { 1 => 'c', default => 'e' };",
                "$a = match ($b) { 1 => 'c', 2 => 'd' };",
            ],
        );
    }

    #[test]
    fn an_arm_with_several_conditions_loses_one_of_them() {
        assert_mutants(
            CODE,
            "$a = match ($b) { 1, 2, => 'c' };",
            &["$a = match ($b) { 2, => 'c' };", "$a = match ($b) { 1, => 'c' };"],
        );
    }

    #[test]
    fn the_only_arm_stays() {
        assert_mutants(CODE, "$a = match ($b) { 1 => 'c' }; $a = match (true) { default => 'c' };", &[]);
    }

    #[test]
    fn an_arm_with_the_result_of_the_default_has_no_mutant() {
        assert_mutants(CODE, "$a = match ($b) { 1 => 'c', default => 'c' };", &["$a = match ($b) { 1 => 'c' };"]);
        assert_mutants(
            CODE,
            "$a = match ($b) { 1, 2 => 'c', A::B => 'd', default => 'c' };",
            &["$a = match ($b) { 1, 2 => 'c', default => 'c' };", "$a = match ($b) { 1, 2 => 'c', A::B => 'd' };"],
        );
    }

    #[test]
    fn a_later_arm_can_take_the_value_of_a_condition_that_is_not_fixed() {
        assert_mutants(
            CODE,
            "$a = match (true) { $b > 9 => 'c', $b > 5 => 'd', default => 'c' };",
            &[
                "$a = match (true) { $b > 5 => 'd', default => 'c' };",
                "$a = match (true) { $b > 9 => 'c', default => 'c' };",
                "$a = match (true) { $b > 9 => 'c', $b > 5 => 'd' };",
            ],
        );
    }
}
