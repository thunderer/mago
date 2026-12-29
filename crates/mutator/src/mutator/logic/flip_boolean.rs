use indoc::indoc;

use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::cst::Binary;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::facts::Kind;
use crate::facts::Type;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::comparison::is_strictness;
use crate::mutator::logic::is_value_unused;
use crate::mutator::utils::get_boolean;
use crate::mutator::utils::is_equality;
use crate::mutator::utils::unwrap_parenthesized;

#[derive(Debug, Clone, Copy)]
pub struct FlipBoolean;

impl Mutator for FlipBoolean {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "flip-boolean",
            category: MutatorCategory::Logic,
            description: indoc! {"
                Replaces `true` with `false`, and `false` with `true`.

                A test that passes with the other boolean does not check what the code returns, stores, or gives to a
                function at this place.

                The mutator leaves out an operand of `==` or `!=`, and an operand of `===` or `!==` if the analyzer knows
                that the other operand is a boolean. The mutant would do the same as one with the opposite operator.

                It leaves out the condition of a loop, because the loop then never runs again or never ends. It also
                leaves out the `strict` argument of `in_array()`, `array_search()`, and `array_keys()`, because this
                argument selects `===` or `==`.
            "},
            original_example: indoc! {"
                <?php

                function has_access(string $role): bool
                {
                    if ($role === 'guest') {
                        return false;
                    }

                    return is_known_role($role);
                }
            "},
            mutated_example: indoc! {"
                <?php

                function has_access(string $role): bool
                {
                    if ($role === 'guest') {
                        return true;
                    }

                    return is_known_role($role);
                }
            "},
            needs_facts: true,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::Expression]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let Node::Expression(expression) = node else {
            return;
        };

        let Some(value) = get_boolean(expression) else {
            return;
        };

        let span = expression.span();
        let is_left_out = match ctx.get_parent() {
            Some(Node::DoWhile(_) | Node::For(_) | Node::While(_)) => true,
            Some(Node::Binary(binary)) if is_equality(ctx.get_parent()) => is_negated_comparison(ctx, binary, span),
            _ => is_strictness(ctx, span) || is_value_unused(ctx, span),
        };

        if !is_left_out {
            ctx.propose_operator(span, if value { b"false" } else { b"true" });
        }
    }
}

/// Determines whether a comparison with the other boolean gives the opposite result.
///
/// `==` converts the other operand to a boolean, and `===` does not.
fn is_negated_comparison(ctx: &MutationContext<'_, '_>, binary: &Binary<'_>, boolean: Span) -> bool {
    let other = if boolean.is_before(&binary.operator.span()) { binary.rhs } else { binary.lhs };

    !binary.operator.is_identity()
        || get_boolean(unwrap_parenthesized(other)).is_some()
        || get_type(ctx, other)
            .is_some_and(|r#type| r#type.kinds().iter().all(|kind| matches!(kind, Kind::True | Kind::False)))
}

/// Returns the type that the facts give to an expression, unless it has no kinds.
fn get_type(ctx: &MutationContext<'_, '_>, expression: &Expression<'_>) -> Option<Type> {
    ctx.facts.get_type(unwrap_parenthesized(expression).span()).filter(|r#type| !r#type.kinds().is_empty())
}

#[cfg(test)]
mod tests {
    use crate::facts::Kind;
    use crate::tests::assert_mutants;
    use crate::tests::facts::facts;

    const CODE: &str = "flip-boolean";

    #[test]
    fn each_boolean_becomes_the_other_one() {
        assert_mutants(CODE, "return true;", &["return false;"]);
        assert_mutants(CODE, "$a = \\FALSE;", &["$a = true;"]);
        assert_mutants(
            CODE,
            "function f($a = false) { g($a, b: true); }",
            &["function f($a = true) { g($a, b: true); }", "function f($a = false) { g($a, b: false); }"],
        );
        assert_mutants(CODE, "return match (true) { $a => 1 };", &["return match (false) { $a => 1 };"]);
    }

    #[test]
    fn an_operand_of_a_loose_comparison_has_no_mutant() {
        assert_mutants(CODE, "return $a == true || (false) != $a;", &[]);
    }

    #[test]
    fn an_operand_of_a_strict_comparison_with_a_boolean_has_no_mutant() {
        assert_mutants(CODE, "return $a === true;", &["return $a === false;"]);
        facts().with_type("$a", &[Kind::True, Kind::False]).assert_mutants(CODE, "return true !== $a;", &[]);
        facts().with_type("$a", &[Kind::ANY_INTEGER, Kind::False]).assert_mutants(
            CODE,
            "return $a === false;",
            &["return $a === true;"],
        );
    }

    #[test]
    fn the_condition_of_a_loop_has_no_mutant() {
        assert_mutants(CODE, "while (true) { f(); } do { f(); } while (false); for (; true;) { f(); }", &[]);
        assert_mutants(
            CODE,
            "while (true && $a) { f(true); }",
            &["while (false && $a) { f(true); }", "while (true && $a) { f(false); }"],
        );
    }

    #[test]
    fn an_unused_boolean_has_no_mutant() {
        assert_mutants(CODE, "f() || true;", &[]);
    }

    #[test]
    fn the_strict_argument_of_a_search_has_no_mutant() {
        assert_mutants(CODE, "return in_array($a, $b, true);", &[]);
        assert_mutants(CODE, "return array_search(haystack: $b, needle: $a, strict: false);", &[]);
        assert_mutants(CODE, "return array_keys($b, $a, true);", &[]);
        assert_mutants(CODE, "return f($a, $b, true);", &["return f($a, $b, false);"]);
    }

    #[test]
    fn a_boolean_in_the_array_of_a_search_is_not_the_strict_argument() {
        facts().with_type("$a", &[Kind::text(b"b")]).assert_mutants(
            CODE,
            "return in_array($a, ['c' => false], true);",
            &["return in_array($a, ['c' => true], true);"],
        );
    }
}
