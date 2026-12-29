use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::utils::is_constant;
use crate::mutator::utils::is_destructured;
use crate::mutator::utils::unwrap_parenthesized;

#[derive(Debug, Clone, Copy)]
pub struct ReplaceDoubleArrow;

impl Mutator for ReplaceDoubleArrow {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "replace-double-arrow",
            category: MutatorCategory::Array,
            description: indoc! {"
                Replaces `=>` with `>` in an item of an array and in `yield`.

                The key and the value become one value, the result of a comparison, and PHP numbers the item. A test
                notices this if it reads the item by its key, or checks the value.

                In an array, the mutator changes only an item whose key or value PHP computes when the code runs. An
                item of literals and constants is a fixed entry of a table. The mutator also leaves out an array that
                is the target of an assignment.
            "},
            original_example: indoc! {"
                <?php

                function to_row(string $name): array
                {
                    return ['type' => 'user', 'name' => $name];
                }
            "},
            mutated_example: indoc! {"
                <?php

                function to_row(string $name): array
                {
                    return ['type' => 'user', 'name' > $name];
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::KeyValueArrayElement, NodeKind::YieldPair]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        match node {
            Node::KeyValueArrayElement(element) => {
                let is_entry = is_fixed(element.key) && is_fixed(element.value);

                if !is_entry && !is_destructured(ctx, element.span()) {
                    ctx.propose_greater_than(element.key, element.double_arrow, element.value);
                }
            }
            Node::YieldPair(pair) => ctx.propose_greater_than(pair.key, pair.arrow, pair.value),
            _ => {}
        }
    }
}

/// Determines whether an expression has only literals and constants, so that its value is the same in each run.
fn is_fixed(expression: &Expression<'_>) -> bool {
    let elements = match unwrap_parenthesized(expression) {
        Expression::Array(array) => &array.elements,
        Expression::LegacyArray(array) => &array.elements,
        Expression::Literal(_) | Expression::MagicConstant(_) => return true,
        Expression::Binary(binary) => return is_fixed(binary.lhs) && is_fixed(binary.rhs),
        Expression::UnaryPrefix(unary) => return is_fixed(unary.operand),
        expression => return is_constant(expression),
    };

    elements.iter().all(|element| element.get_key().is_none_or(is_fixed) && element.get_value().is_none_or(is_fixed))
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "replace-double-arrow";

    #[test]
    fn an_item_becomes_a_comparison() {
        assert_mutants(CODE, "f(['a' => $b]);", &["f(['a' > $b]);"]);
        assert_mutants(CODE, "f(array(g() => 1));", &["f(array(g() > 1));"]);
        assert_mutants(CODE, "f(['a' => &$b]);", &["f(['a' > $b]);"]);
    }

    #[test]
    fn a_yielded_pair_becomes_a_comparison() {
        assert_mutants(CODE, "function f() { yield 'a' => 1; }", &["function f() { yield 'a' > 1; }"]);
    }

    #[test]
    fn the_comparison_keeps_its_operands() {
        assert_mutants(CODE, "f([$a ?? $b => $c ?: $d]);", &["f([($a ?? $b) > ($c ?: $d)]);"]);
    }

    #[test]
    fn a_fixed_entry_is_ignored() {
        assert_mutants(CODE, "f(['a' => 1, B => C::D, 2 => -3, 'e' => ['f' => 60 * 60]]);", &[]);
        assert_mutants(CODE, "f(['a' => ['b', $c]]);", &["f(['a' > ['b', $c]]);"]);
    }

    #[test]
    fn the_target_of_an_assignment_is_ignored() {
        assert_mutants(CODE, "['a' => $b] = $c; foreach ($d as ['e' => [$f]]) {}", &[]);
    }
}
