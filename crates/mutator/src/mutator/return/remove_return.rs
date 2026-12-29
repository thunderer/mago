use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_syntax::cst::Return;
use mago_syntax::cst::Statement;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::r#loop::is_only_exit;
use crate::mutator::statement::Next;
use crate::mutator::statement::get_next;
use crate::mutator::statement::propose_statement_removal;
use crate::mutator::utils::is_null;

#[derive(Debug, Clone, Copy)]
pub struct RemoveReturn;

impl Mutator for RemoveReturn {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-return",
            category: MutatorCategory::Return,
            description: indoc! {"
                Removes a `return` statement, so that the code after it runs.

                The mutator leaves out a `return` with no code after it. There, PHP leaves the function without the
                statement too, and the other mutator of this category changes the value. It also leaves out a `return`
                before another one with the same value, and the only way out of an endless loop.
            "},
            original_example: indoc! {"
                <?php

                function send(Mailer $mailer, ?Message $message): void
                {
                    if ($message === null) {
                        return;
                    }

                    $mailer->send($message);
                }
            "},
            mutated_example: indoc! {"
                <?php

                function send(Mailer $mailer, ?Message $message): void
                {
                    if ($message === null) {
                       \x20
                    }

                    $mailer->send($message);
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::Return]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let Node::Return(r#return) = node else {
            return;
        };

        let has_effect = match get_next(ctx, r#return.span()) {
            Next::Statement(Statement::Return(next)) => get_value_text(ctx, r#return) != get_value_text(ctx, next),
            Next::Statement(_) | Next::Jump => true,
            Next::End => false,
        };

        if has_effect && !is_only_exit(ctx, r#return.span()) {
            propose_statement_removal(ctx, r#return.span(), &r#return.terminator);
        }
    }
}

/// Returns the text of a returned value, or `None` for `null` and for a `return` without a value.
fn get_value_text<'ctx>(ctx: &MutationContext<'ctx, '_>, r#return: &Return<'_>) -> Option<&'ctx [u8]> {
    r#return.value.filter(|value| !is_null(value)).map(|value| ctx.get_text(value.span()))
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "remove-return";

    #[test]
    fn the_code_after_the_statement_runs() {
        assert_mutants(
            CODE,
            "function a($b): int { if ($b) { return 1; } return 2; }",
            &["function a($b): int { if ($b) {  } return 2; }"],
        );
        assert_mutants(
            CODE,
            "function a($b): void { if ($b) return; else c(); d(); }",
            &["function a($b): void { if ($b) ; else c(); d(); }"],
        );
        assert_mutants(CODE, "if ($a) { return; } b();", &["if ($a) {  } b();"]);
    }

    #[test]
    fn a_statement_with_no_code_after_it_is_left_out() {
        assert_mutants(CODE, "function a(): void { b(); return; }", &[]);
        assert_mutants(CODE, "function a() { return b(); }", &[]);
        assert_mutants(CODE, "function a($b) { if ($b) { return 1; } else { return 2; } }", &[]);
        assert_mutants(CODE, "function a() { return b(); function c() {} }", &[]);
        assert_mutants(CODE, "function a() { try { return 1; } finally { b(); } }", &[]);
        assert_mutants(CODE, "class A { function __construct() { b(function () { return 1; }); c(); } }", &[]);
    }

    #[test]
    fn a_case_goes_on_with_the_next_one() {
        assert_mutants(
            CODE,
            "function a($b) { switch ($b) { case 1: return 1; case 2: return 2; } }",
            &["function a($b) { switch ($b) { case 1:  case 2: return 2; } }"],
        );
    }

    #[test]
    fn a_break_leads_to_the_code_after_its_statement() {
        assert_mutants(CODE, "function a($b) { switch ($b) { case 1: return 1; break; } }", &[]);
        assert_mutants(
            CODE,
            "function a($b) { switch ($b) { case 1: return 1; break; } return 2; }",
            &["function a($b) { switch ($b) { case 1:  break; } return 2; }"],
        );
        assert_mutants(CODE, "function a($b) { while ($b) { switch ($b) { case 1: return 1; break 2; } c(); } }", &[]);
    }

    #[test]
    fn a_loop_goes_on() {
        assert_mutants(
            CODE,
            "function a($b) { foreach ($b as $c) { d($c); return $c; } }",
            &["function a($b) { foreach ($b as $c) { d($c);  } }"],
        );
    }

    #[test]
    fn a_statement_in_finally_overrides_another_jump() {
        assert_mutants(
            CODE,
            "function a() { try { b(); } finally { return 1; } }",
            &["function a() { try { b(); } finally {  } }"],
        );
    }

    #[test]
    fn a_statement_before_the_same_one_is_left_out() {
        assert_mutants(CODE, "function a($b) { if (c()) { return $b; } return $b; }", &[]);
        assert_mutants(CODE, "function a($b) { if (c()) { return; } return null; }", &[]);
        assert_mutants(
            CODE,
            "function a($b) { if (c()) { return $b; } return null; }",
            &["function a($b) { if (c()) {  } return null; }"],
        );
    }

    #[test]
    fn the_only_way_out_of_an_endless_loop_is_left_out() {
        assert_mutants(CODE, "function a() { for (;;) { if (b()) { return 1; } } }", &[]);
        assert_mutants(
            CODE,
            "function a() { for (;;) { if (b()) { return 1; } c() ?: throw new E(); } }",
            &["function a() { for (;;) { if (b()) {  } c() ?: throw new E(); } }"],
        );
    }
}
