use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::BinaryOperator;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::condition::get_choice;
use crate::mutator::r#loop::get_truth;
use crate::mutator::utils::unwrap_parenthesized;

#[derive(Debug, Clone, Copy)]
pub struct NegateCondition;

impl Mutator for NegateCondition {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "negate-condition",
            category: MutatorCategory::Condition,
            description: indoc! {"
                Puts `!` in front of the condition of an `if` or an `elseif`, so that the other branch runs.

                The mutator leaves out a comparison, a logical operation, an `instanceof`, and a condition that starts
                with `!`. The mutators of these operators change such a condition. It also leaves out `true`, `false`,
                and integers, which decide nothing at run time, and a condition that selects the same code for both
                values.
            "},
            original_example: indoc! {"
                <?php

                function get_greeting(User $user): string
                {
                    if ($user->is_guest()) {
                        return 'Welcome!';
                    }

                    return 'Welcome back!';
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_greeting(User $user): string
                {
                    if (!$user->is_guest()) {
                        return 'Welcome!';
                    }

                    return 'Welcome back!';
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::If, NodeKind::IfColonDelimitedBodyElseIfClause, NodeKind::IfStatementBodyElseIfClause]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let Some(choice) = get_choice(ctx, node) else {
            return;
        };

        if !choice.is_same && !has_boolean_operator(choice.condition) && get_truth(choice.condition).is_none() {
            ctx.propose_operator(choice.condition.span(), &ctx.get_negated_text(choice.condition));
        }
    }
}

/// Determines whether an expression is an operation that always gives `true` or `false`.
fn has_boolean_operator(expression: &Expression<'_>) -> bool {
    match unwrap_parenthesized(expression) {
        Expression::Binary(binary) => {
            binary.operator.is_logical()
                || binary.operator.is_instanceof()
                || (binary.operator.is_comparison() && !matches!(binary.operator, BinaryOperator::Spaceship(_)))
        }
        Expression::UnaryPrefix(unary) => unary.operator.is_not(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "negate-condition";

    #[test]
    fn the_condition_of_an_if_and_an_elseif_changes() {
        assert_mutants(CODE, "if (f()) { g(); }", &["if (!f()) { g(); }"]);
        assert_mutants(
            CODE,
            "if ($a->b): f(); elseif (C): g(); endif;",
            &["if (!$a->b): f(); elseif (C): g(); endif;", "if ($a->b): f(); elseif (!C): g(); endif;"],
        );
        assert_mutants(
            CODE,
            "if ($a) f(); elseif ($b) g();",
            &["if (!$a) f(); elseif ($b) g();", "if ($a) f(); elseif (!$b) g();"],
        );
    }

    #[test]
    fn the_whole_condition_is_negated() {
        assert_mutants(CODE, "if ($a = f()) { g(); }", &["if (!($a = f())) { g(); }"]);
        assert_mutants(CODE, "if ($a ?? $b) { g(); }", &["if (!($a ?? $b)) { g(); }"]);
        assert_mutants(CODE, "if ($a % 2) { g(); }", &["if (!($a % 2)) { g(); }"]);
        assert_mutants(CODE, "if ($a <=> $b) { g(); }", &["if (!($a <=> $b)) { g(); }"]);
        assert_mutants(CODE, "if (($a)) { g(); }", &["if (!($a)) { g(); }"]);
    }

    #[test]
    fn an_operation_with_a_boolean_result_has_no_mutant() {
        for condition in ["$a === $b", "$a < $b", "($a && $b)", "$a xor $b", "$a instanceof B", "!$a", "(!$a)"] {
            assert_mutants(CODE, &format!("if ({condition}) {{ f(); }}"), &[]);
        }
    }

    #[test]
    fn a_condition_that_decides_nothing_has_no_mutant() {
        assert_mutants(CODE, "if (true) { f(); }", &[]);
        assert_mutants(CODE, "if (0) { f(); }", &[]);
        assert_mutants(CODE, "if ($a) { } else { ; }", &[]);
        assert_mutants(CODE, "if ($a) { f(); } else f();", &[]);
        assert_mutants(
            CODE,
            "if ($a) { f(); } elseif ($b) { f(); }",
            &["if (!$a) { f(); } elseif ($b) { f(); }", "if ($a) { f(); } elseif (!$b) { f(); }"],
        );
    }

    #[test]
    fn other_conditions_have_no_mutant() {
        assert_mutants(CODE, "while ($a) { f(); } $b = $a ? 1 : 2;", &[]);
    }
}
