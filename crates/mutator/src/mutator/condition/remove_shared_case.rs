use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::condition::get_cases;
use crate::mutator::condition::has_code;
use crate::mutator::condition::is_shared;
use crate::mutator::condition::runs_same_without_label;

#[derive(Debug, Clone, Copy)]
pub struct RemoveSharedCase;

impl Mutator for RemoveSharedCase {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-shared-case",
            category: MutatorCategory::Condition,
            description: indoc! {"
                Removes one of several `case` or `default` labels that share their statements. The statements stay for
                the other labels.

                A value that needs the label then selects the `default`, or nothing.

                The mutator leaves out a label if this runs the same statements, such as a `case` that shares its
                statements with the `default`.
            "},
            original_example: indoc! {"
                <?php

                function get_days(string $month): int
                {
                    switch ($month) {
                        case 'april':
                        case 'june':
                            return 30;
                        default:
                            return 31;
                    }
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_days(string $month): int
                {
                    switch ($month) {
                        case 'april':
                       \x20
                            return 30;
                        default:
                            return 31;
                    }
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::SwitchCase]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let Node::SwitchCase(case) = node else {
            return;
        };

        let Some((cases, index)) = get_cases(ctx, case) else {
            return;
        };

        if !is_shared(cases, index) || runs_same_without_label(ctx, cases, index) {
            return;
        }

        let span = case.span();

        ctx.propose(if has_code(case) { span.to_end(case.separator().span().end) } else { span }, "");
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "remove-shared-case";

    #[test]
    fn each_label_goes_away_and_the_statements_stay() {
        assert_mutants(
            CODE,
            "switch ($a) { case 1: case 2; f(); break; default: g(); }",
            &[
                "switch ($a) {  case 2; f(); break; default: g(); }",
                "switch ($a) { case 1:  f(); break; default: g(); }",
            ],
        );
        assert_mutants(
            CODE,
            "switch ($a) { case 1: ; case 2: f(); }",
            &["switch ($a) {  case 2: f(); }", "switch ($a) { case 1: ;  f(); }"],
        );
    }

    #[test]
    fn a_label_with_its_own_statements_has_no_mutant() {
        assert_mutants(CODE, "switch ($a) { case 1: f(); case 2: g(); break; case 3: }", &[]);
    }

    #[test]
    fn a_label_beside_the_default_has_no_mutant() {
        assert_mutants(CODE, "switch ($a) { case 1: default: f(); }", &["switch ($a) { case 1:  f(); }"]);
        assert_mutants(CODE, "switch ($a) { case 1: case 2: f(); break; default: f(); }", &[]);
    }

    #[test]
    fn a_later_case_can_take_the_value_of_a_label_that_is_not_fixed() {
        assert_mutants(
            CODE,
            "switch (true) { case $a > 9: default: f(); break; case $a > 5: g(); }",
            &[
                "switch (true) {  default: f(); break; case $a > 5: g(); }",
                "switch (true) { case $a > 9:  f(); break; case $a > 5: g(); }",
            ],
        );
    }

    #[test]
    fn labels_that_do_nothing_have_no_mutant() {
        assert_mutants(CODE, "switch ($a) { case 1: f(); break; case 2: default: break; }", &[]);
        assert_mutants(
            CODE,
            "switch ($a) { case 1: case 2: break; default: f(); }",
            &["switch ($a) {  case 2: break; default: f(); }", "switch ($a) { case 1:  break; default: f(); }"],
        );
    }
}
