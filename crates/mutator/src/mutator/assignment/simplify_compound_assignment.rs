use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::AssignmentOperator;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;

#[derive(Debug, Clone, Copy)]
pub struct SimplifyCompoundAssignment;

impl Mutator for SimplifyCompoundAssignment {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "simplify-compound-assignment",
            category: MutatorCategory::Assignment,
            description: indoc! {"
                Replaces a compound assignment, such as `+=`, `.=`, or `??=`, with `=`.

                The variable then gets the right value only, and its value from before has no effect.
            "},
            original_example: indoc! {"
                <?php

                function join_names(array $users): string
                {
                    $names = '';
                    foreach ($users as $user) {
                        $names .= $user->name . ' ';
                    }

                    return $names;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function join_names(array $users): string
                {
                    $names = '';
                    foreach ($users as $user) {
                        $names = $user->name . ' ';
                    }

                    return $names;
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::Assignment]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        if let Node::Assignment(assignment) = node
            && !matches!(assignment.operator, AssignmentOperator::Assign(_))
        {
            ctx.propose_operator(assignment.operator.span(), b"=");
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "simplify-compound-assignment";

    #[test]
    fn each_compound_operator_becomes_a_plain_assignment() {
        for operator in ["+=", "-=", "*=", "/=", "%=", "**=", ".=", "&=", "|=", "^=", "<<=", ">>=", "??="] {
            assert_mutants(CODE, &format!("$a->b {operator} $c;"), &["$a->b = $c;"]);
        }
    }

    #[test]
    fn a_plain_assignment_has_no_mutant() {
        assert_mutants(CODE, "$a = $b; [$a, $b] = $c; $a = &$b;", &[]);
    }
}
