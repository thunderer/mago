use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Access;
use mago_syntax::cst::BinaryOperator;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_syntax::cst::Variable;
use mago_syntax::token::Precedence;
use mago_text_edit::TextEdit;

use crate::context::MutationContext;
use crate::context::parenthesize;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::utils::unwrap_parenthesized;

#[derive(Debug, Clone, Copy)]
pub struct ReplaceEqualityWithAssignment;

impl Mutator for ReplaceEqualityWithAssignment {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "replace-equality-with-assignment",
            category: MutatorCategory::Assignment,
            description: indoc! {"
                Replaces `==` with `=`, if the left operand can take a value: a variable, a property, or an element
                of an array.

                The comparison then writes the right value to the left operand, and its result is that value.
            "},
            original_example: indoc! {"
                <?php

                function is_admin(string $role): bool
                {
                    if ($role == 'admin') {
                        return true;
                    }

                    return false;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function is_admin(string $role): bool
                {
                    if ($role = 'admin') {
                        return true;
                    }

                    return false;
                }
            "},
            needs_facts: false,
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

        let BinaryOperator::Equal(operator) = binary.operator else {
            return;
        };

        let target = unwrap_parenthesized(binary.lhs);
        if !is_writable(target, false) {
            return;
        }

        let mut edits = vec![ctx.replace_token(operator, b"=")];
        if matches!(binary.lhs, Expression::Parenthesized(_)) {
            edits.push(TextEdit::replace(binary.lhs.span(), ctx.get_text(target.span())));
        }

        if ctx.needs_parentheses(operator, Precedence::Assignment) {
            parenthesize(binary.span(), &mut edits);
        }

        ctx.propose_edits(edits);
    }
}

/// Determines whether PHP compiles an assignment to an expression.
///
/// `$this` takes no value, but an element of it does, so `is_base` is set for the array of an element.
fn is_writable(expression: &Expression<'_>, is_base: bool) -> bool {
    match expression {
        Expression::Variable(Variable::Direct(variable)) => is_base || variable.name != b"$this",
        Expression::Variable(_) | Expression::Access(Access::Property(_) | Access::StaticProperty(_)) => true,
        Expression::ArrayAccess(access) => is_writable(access.array, true),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "replace-equality-with-assignment";

    #[test]
    fn a_left_operand_that_takes_a_value_gets_the_right_one() {
        assert_mutants(CODE, "if ($a == 1) { f(); }", &["if ($a = 1) { f(); }"]);
        assert_mutants(CODE, "if ($a->b == 1) { f(); }", &["if ($a->b = 1) { f(); }"]);
        assert_mutants(CODE, "if (A::$b == 1) { f(); }", &["if (A::$b = 1) { f(); }"]);
        assert_mutants(CODE, "if ($a['b'][0] == 1) { f(); }", &["if ($a['b'][0] = 1) { f(); }"]);
        assert_mutants(CODE, "if ($this->a[0] == 1) { f(); }", &["if ($this->a[0] = 1) { f(); }"]);
        assert_mutants(CODE, "if ($this[0] == 1) { f(); }", &["if ($this[0] = 1) { f(); }"]);
    }

    #[test]
    fn an_operand_that_takes_no_value_has_no_mutant() {
        assert_mutants(CODE, "if ($this == $a) { f(); }", &[]);
        assert_mutants(CODE, "if (f() == 1) { f(); }", &[]);
        assert_mutants(CODE, "if (f()[0] == 1) { f(); }", &[]);
        assert_mutants(CODE, "if (A::B == 1) { f(); }", &[]);
        assert_mutants(CODE, "if (1 == $a) { f(); }", &[]);
        assert_mutants(CODE, "if ($a?->b == 1) { f(); }", &[]);
    }

    #[test]
    fn the_assignment_keeps_the_grouping_of_the_comparison() {
        assert_mutants(CODE, "$a = $b == 1 && $c;", &["$a = ($b = 1) && $c;"]);
        assert_mutants(CODE, "$a = !$b == 1;", &[]);
        assert_mutants(CODE, "$a = $b == $c + 1;", &["$a = $b = $c + 1;"]);
        assert_mutants(CODE, "$a = ($b) == 1;", &["$a = $b = 1;"]);
    }

    #[test]
    fn other_comparisons_have_no_mutant() {
        assert_mutants(CODE, "$a = $b === 1; $a = $b != 1; $a = $b <=> 1;", &[]);
    }
}
