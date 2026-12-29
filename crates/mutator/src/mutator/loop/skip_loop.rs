use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_text_edit::TextEdit;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::r#loop::always_jumps;
use crate::mutator::r#loop::can_continue_loop;
use crate::mutator::r#loop::get_condition;
use crate::mutator::r#loop::get_elements;
use crate::mutator::r#loop::get_truth;
use crate::mutator::r#loop::is_only_exit;

#[derive(Debug, Clone, Copy)]
pub struct SkipLoop;

impl Mutator for SkipLoop {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "skip-loop",
            category: MutatorCategory::Loop,
            description: indoc! {"
                Makes a loop end before its first iteration.

                The condition of a `while` or a `for` loop becomes `false`, and a `foreach` loop gets `[]`. The first
                part of a `for` header still runs, and so do the conditions before the last one, because only the last
                one decides. The body of a `do-while` loop always runs once, so its mutant does not repeat the body.

                The mutator leaves out a loop that already ends there. It also leaves out a loop with the only way out
                of an endless loop around it, because the mutant only costs time.
            "},
            original_example: indoc! {"
                <?php

                function get_total(array $prices): int
                {
                    $total = 0;
                    foreach ($prices as $price) {
                        $total += $price;
                    }

                    return $total;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_total(array $prices): int
                {
                    $total = 0;
                    foreach ([] as $price) {
                        $total += $price;
                    }

                    return $total;
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::DoWhile, NodeKind::For, NodeKind::Foreach, NodeKind::While]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let is_left_out = match node {
            Node::DoWhile(r#loop) => always_jumps(r#loop.statement) && !can_continue_loop(node),
            node => is_only_exit(ctx, node.span()),
        };

        if is_left_out {
            return;
        }

        if let Node::Foreach(r#loop) = node {
            if !get_elements(r#loop.expression).is_some_and(<[_]>::is_empty) {
                ctx.propose_operator(r#loop.expression.span(), b"[]");
            }

            return;
        }

        match (get_condition(node), node) {
            (Some(condition), _) if get_truth(condition) != Some(false) => {
                ctx.propose_operator(condition.span(), b"false");
            }
            (None, Node::For(r#loop)) => {
                ctx.propose_edits(vec![TextEdit::insert(r#loop.conditions_semicolon.start.offset, "false")]);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "skip-loop";

    #[test]
    fn the_body_of_each_loop_does_not_run() {
        assert_mutants(CODE, "while ($a = f()) { g($a); }", &["while (false) { g($a); }"]);
        assert_mutants(CODE, "for ($a = 0; $a < 9; $a++) { f(); }", &["for ($a = 0; false; $a++) { f(); }"]);
        assert_mutants(
            CODE,
            "foreach (f() as $a => &$b): g(); endforeach;",
            &["foreach ([] as $a => &$b): g(); endforeach;"],
        );
    }

    #[test]
    fn the_body_of_a_do_while_loop_runs_once() {
        assert_mutants(CODE, "do { f(); } while (g());", &["do { f(); } while (false);"]);
    }

    #[test]
    fn only_the_last_condition_of_a_for_loop_decides() {
        assert_mutants(CODE, "for (; f(), $a < 9;) { g(); }", &["for (; f(), false;) { g(); }"]);
        assert_mutants(CODE, "for (; $a < 9, false;) { g(); }", &[]);
        assert_mutants(CODE, "for (;;) { return; }", &["for (;false;) { return; }"]);
    }

    #[test]
    fn a_loop_that_already_ends_there_has_no_mutant() {
        assert_mutants(CODE, "while (false) { f(); } while ((0)) { f(); }", &[]);
        assert_mutants(CODE, "do { f(); } while (\\false);", &[]);
        assert_mutants(CODE, "foreach ([] as $a) { f(); } foreach (array() as $a) { f(); }", &[]);
        assert_mutants(CODE, "foreach ([$b] as $a) { f(); }", &["foreach ([] as $a) { f(); }"]);
    }

    #[test]
    fn a_do_while_loop_that_never_gets_to_its_condition_has_no_mutant() {
        assert_mutants(CODE, "do { f(); break; } while ($a);", &[]);
        assert_mutants(
            CODE,
            "do { if ($a) { continue; } break; } while ($b);",
            &["do { if ($a) { continue; } break; } while (false);"],
        );
    }

    #[test]
    fn the_only_way_out_of_an_endless_loop_stays() {
        assert_mutants(
            CODE,
            "while (true) { foreach (f() as $a) { return $a; } }",
            &["while (false) { foreach (f() as $a) { return $a; } }"],
        );
        assert_mutants(
            CODE,
            "while (true) { foreach (f() as $a) { break; } }",
            &["while (false) { foreach (f() as $a) { break; } }", "while (true) { foreach ([] as $a) { break; } }"],
        );
    }
}
