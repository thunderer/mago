use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_syntax::token::GetPrecedence;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::string::get_known_text;
use crate::mutator::string::get_left_neighbor;

#[derive(Debug, Clone, Copy)]
pub struct SwapConcatOperands;

impl Mutator for SwapConcatOperands {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "swap-concat-operands",
            category: MutatorCategory::String,
            description: indoc! {"
                Swaps the two operands beside a `.`.

                The new string has the same parts in another order. A test that passes does not check the whole string.

                In a chain such as `$a . $b . $c`, each `.` gives one mutant: `$b . $a . $c` and `$a . $c . $b`. The
                mutator leaves out two operands that give the same string in both orders, such as equal ones, or an empty
                string beside another operand.
            "},
            original_example: indoc! {"
                <?php

                function get_key(string $prefix, string $name): string
                {
                    return $prefix . $name;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_key(string $prefix, string $name): string
                {
                    return $name . $prefix;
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

        if !binary.operator.is_concatenation() {
            return;
        }

        let (lhs, rhs) = (get_left_neighbor(binary), binary.rhs);
        let is_same = match (get_known_text(ctx, lhs), get_known_text(ctx, rhs)) {
            (Some(left), Some(right)) => [left.as_slice(), &right].concat() == [right.as_slice(), &left].concat(),
            (Some(text), None) | (None, Some(text)) => text.is_empty(),
            (None, None) => ctx.get_text(lhs.span()) == ctx.get_text(rhs.span()),
        };

        if !is_same {
            ctx.propose_swapped_expressions(lhs, rhs, binary.operator.precedence());
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::facts::Kind;
    use crate::tests::assert_mutants;
    use crate::tests::facts::facts;

    const CODE: &str = "swap-concat-operands";

    #[test]
    fn each_operator_of_a_chain_swaps_the_operands_beside_it() {
        assert_mutants(CODE, "$a = $b . 'c';", &["$a = 'c' . $b;"]);
        assert_mutants(CODE, "$a = $b . '-' . $c;", &["$a = '-' . $b . $c;", "$a = $b . $c . '-';"]);
        assert_mutants(CODE, "$a = $b . ($c . $d);", &["$a = ($c . $d) . $b;", "$a = $b . ($d . $c);"]);
    }

    #[test]
    fn the_operands_keep_their_grouping_and_tokens() {
        assert_mutants(CODE, "$a = $b . $c + 1;", &["$a = $c + 1 . $b;"]);
        assert_mutants(CODE, "$a = $b . fn() => $c;", &["$a = (fn() => $c) . $b;"]);
        assert_mutants(CODE, "$a = 2 .$b;", &["$a = $b . 2;"]);
    }

    #[test]
    fn operands_that_give_the_same_string_in_both_orders_have_no_mutant() {
        assert_mutants(CODE, "$a = $b . $b; $a = 'x' . \"x\"; $a = 'ab' . 'abab'; $a = '' . $b;", &[]);
        assert_mutants(CODE, "$a = 'ab' . 'ba';", &["$a = 'ba' . 'ab';"]);
        facts().with_type("B", &[Kind::text(b"x")]).assert_mutants(CODE, "$a = B . 'x';", &[]);
        facts().with_type("B", &[Kind::text(b"y")]).assert_mutants(CODE, "$a = B . 'x';", &["$a = 'x' . B;"]);
    }

    #[test]
    fn other_operators_have_no_mutant() {
        assert_mutants(CODE, "$a = $b + $c; $a .= $b;", &[]);
    }
}
