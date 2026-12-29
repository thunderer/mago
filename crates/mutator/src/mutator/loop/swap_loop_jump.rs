use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::r#loop::get_level;
use crate::mutator::r#loop::has_one_iteration;
use crate::mutator::r#loop::loses_exit;
use crate::mutator::utils::get_enclosing_loops;

#[derive(Debug, Clone, Copy)]
pub struct SwapLoopJump;

impl Mutator for SwapLoopJump {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "swap-loop-jump",
            category: MutatorCategory::Loop,
            description: indoc! {"
                Replaces `break` with `continue`, and `continue` with `break`. The number of levels stays.

                The loop then goes on where it ended before, or ends where it went on.

                The mutator leaves out a jump to a `switch`, because `break` and `continue` do the same there. It also
                leaves out a jump to a loop that has no next iteration, such as `do { } while (false)`, and a `break`
                that is the only way out of an endless loop.
            "},
            original_example: indoc! {"
                <?php

                function find_admin(array $users): ?User
                {
                    $admin = null;
                    foreach ($users as $user) {
                        if ($user->is_admin()) {
                            $admin = $user;
                            break;
                        }
                    }

                    return $admin;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function find_admin(array $users): ?User
                {
                    $admin = null;
                    foreach ($users as $user) {
                        if ($user->is_admin()) {
                            $admin = $user;
                            continue;
                        }
                    }

                    return $admin;
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::Break, NodeKind::Continue]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let (keyword, level, replacement): (_, _, &[u8]) = match node {
            Node::Break(node) => (node.r#break.span, node.level, b"continue"),
            Node::Continue(node) => (node.r#continue.span, node.level, b"break"),
            _ => return,
        };

        let target = get_level(level).checked_sub(1).and_then(|index| get_enclosing_loops(ctx).nth(index));
        let Some(target) = target else {
            return;
        };

        let is_trap = matches!(node, Node::Break(_)) && loses_exit(target, node.span());
        if !matches!(target, Node::Switch(_)) && !has_one_iteration(target) && !is_trap {
            ctx.propose_operator(keyword, replacement);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "swap-loop-jump";

    #[test]
    fn each_jump_becomes_the_other_one() {
        assert_mutants(
            CODE,
            "foreach ($a as $b) { if ($b) { break; } f(); }",
            &["foreach ($a as $b) { if ($b) { continue; } f(); }"],
        );
        assert_mutants(
            CODE,
            "while (f()) { if ($b) { continue; } g(); }",
            &["while (f()) { if ($b) { break; } g(); }"],
        );
    }

    #[test]
    fn the_level_stays() {
        assert_mutants(
            CODE,
            "while (f()) { while (g()) { break 2; } }",
            &["while (f()) { while (g()) { continue 2; } }"],
        );
    }

    #[test]
    fn a_jump_to_a_switch_has_no_mutant() {
        assert_mutants(CODE, "while (f()) { switch ($a) { case 1: break; case 2: continue 1; } }", &[]);
        assert_mutants(CODE, "switch ($a) { case 1: while (f()) { break 2; } }", &[]);
    }

    #[test]
    fn a_jump_from_a_switch_to_a_loop_has_a_mutant() {
        assert_mutants(
            CODE,
            "while (f()) { switch ($a) { case 1: continue 2; } g(); }",
            &["while (f()) { switch ($a) { case 1: break 2; } g(); }"],
        );
        assert_mutants(
            CODE,
            "switch ($a) { case 1: while (f()) { break; } }",
            &["switch ($a) { case 1: while (f()) { continue; } }"],
        );
    }

    #[test]
    fn a_loop_without_a_next_iteration_has_no_mutant() {
        assert_mutants(CODE, "do { if ($a) { break; } f(); } while (false);", &[]);
        assert_mutants(CODE, "foreach ([$a] as $b) { if ($b) { continue; } f(); }", &[]);
        assert_mutants(
            CODE,
            "foreach ([...$a] as $b) { if ($b) { continue; } f(); }",
            &["foreach ([...$a] as $b) { if ($b) { break; } f(); }"],
        );
    }

    #[test]
    fn the_only_way_out_of_an_endless_loop_stays() {
        assert_mutants(CODE, "while (true) { if (f()) { break; } }", &[]);
        assert_mutants(
            CODE,
            "while (true) { if (f()) { break; } if (g()) { return; } }",
            &["while (true) { if (f()) { continue; } if (g()) { return; } }"],
        );
        assert_mutants(
            CODE,
            "while (f()) { while (true) { break 2; } }",
            &["while (f()) { while (true) { continue 2; } }"],
        );
        assert_mutants(
            CODE,
            "while (true) { if (f()) { continue; } g(); }",
            &["while (true) { if (f()) { break; } g(); }"],
        );
    }
}
