use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Construct;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_syntax::token::GetPrecedence;

use crate::context::MutationContext;
use crate::facts::Kind;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::r#type::is_coalesce;
use crate::mutator::utils::get_type;
use crate::mutator::utils::is_null;
use crate::mutator::utils::unwrap_parenthesized;

#[derive(Debug, Clone, Copy)]
pub struct SwapCoalesceOperands;

impl Mutator for SwapCoalesceOperands {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "swap-coalesce-operands",
            category: MutatorCategory::Type,
            description: indoc! {"
                Swaps the two values next to a `??` operator.

                `??` takes the first value that is not `null`, so the order decides if both have a value. A test in
                which only one of them has a value does not check the order. In a chain, each mutant swaps two
                neighbors.

                The mutator leaves out a value that is always `null`, because its place does not matter. It also leaves
                out `throw` and `exit` on the right, because in the first place they always run.
            "},
            original_example: indoc! {"
                <?php

                function get_display_name(?string $nickname, ?string $name): ?string
                {
                    return $nickname ?? $name;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_display_name(?string $nickname, ?string $name): ?string
                {
                    return $name ?? $nickname;
                }
            "},
            needs_facts: true,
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

        if !is_coalesce(binary) {
            return;
        }

        let (lhs, rhs) = (get_last_value(binary.lhs), get_first_value(binary.rhs));
        let get_text = |value| ctx.get_text(unwrap_parenthesized(value).span());

        if !leaves(rhs) && !is_always_null(ctx, lhs) && !is_always_null(ctx, rhs) && get_text(lhs) != get_text(rhs) {
            ctx.propose_swapped_expressions(lhs, rhs, binary.operator.precedence());
        }
    }
}

/// Returns the first value that `??` reads in an expression, which can be a chain.
fn get_first_value<'ast, 'arena>(mut expression: &'ast Expression<'arena>) -> &'ast Expression<'arena> {
    while let Expression::Binary(binary) = unwrap_parenthesized(expression)
        && is_coalesce(binary)
    {
        expression = binary.lhs;
    }

    expression
}

/// Returns the last value that `??` reads in an expression, which can be a chain.
fn get_last_value<'ast, 'arena>(mut expression: &'ast Expression<'arena>) -> &'ast Expression<'arena> {
    while let Expression::Binary(binary) = unwrap_parenthesized(expression)
        && is_coalesce(binary)
    {
        expression = binary.rhs;
    }

    expression
}

/// Determines whether an expression has no value, because the code after it never runs.
fn leaves(expression: &Expression<'_>) -> bool {
    matches!(
        unwrap_parenthesized(expression),
        Expression::Throw(_) | Expression::Construct(Construct::Die(_) | Construct::Exit(_))
    )
}

fn is_always_null(ctx: &MutationContext<'_, '_>, expression: &Expression<'_>) -> bool {
    is_null(expression) || get_type(ctx, expression).is_some_and(|r#type| r#type.get_value() == Some(Kind::Null))
}

#[cfg(test)]
mod tests {
    use crate::facts::Kind;
    use crate::tests::assert_mutants;
    use crate::tests::facts::facts;

    const CODE: &str = "swap-coalesce-operands";

    #[test]
    fn the_operands_change_places() {
        assert_mutants(CODE, "return $a['b'] ?? 'c';", &["return 'c' ?? $a['b'];"]);
        assert_mutants(CODE, "return $a ?? $b = 1;", &["return ($b = 1) ?? $a;"]);
        assert_mutants(CODE, "return $a ?? ($b ? 1 : 2);", &["return ($b ? 1 : 2) ?? $a;"]);
    }

    #[test]
    fn a_chain_swaps_neighbors() {
        assert_mutants(CODE, "return $a ?? $b ?? $c;", &["return $b ?? $a ?? $c;", "return $a ?? $c ?? $b;"]);
        assert_mutants(CODE, "return ($a ?? $b) ?? $c;", &["return ($b ?? $a) ?? $c;", "return ($a ?? $c) ?? $b;"]);
    }

    #[test]
    fn a_value_that_is_always_null_has_no_mutant() {
        assert_mutants(CODE, "return $a ?? null; return NULL ?? $a;", &[]);
        facts().with_type("$b", &[Kind::Null]).assert_mutants(CODE, "return $a ?? $b;", &[]);
        facts().with_type("$b", &[Kind::Null, Kind::True]).assert_mutants(
            CODE,
            "return $a ?? $b;",
            &["return $b ?? $a;"],
        );
    }

    #[test]
    fn the_same_value_twice_has_no_mutant() {
        assert_mutants(CODE, "return $a ?? ($a);", &[]);
    }

    #[test]
    fn code_that_never_gives_a_value_has_no_mutant() {
        assert_mutants(CODE, "return $a ?? exit(1); return $a ?? die();", &[]);
        assert_mutants(CODE, "return $a ?? $b ?? throw new E();", &["return $b ?? $a ?? throw new E();"]);
    }
}
