use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_syntax::cst::Statement;
use mago_syntax::cst::Try;
use mago_text_edit::TextEdit;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::r#loop::always_jumps;
use crate::mutator::statement::is_empty;
use crate::mutator::utils::is_unbraced_body;

#[derive(Debug, Clone, Copy)]
pub struct InlineFinally;

impl Mutator for InlineFinally {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "inline-finally",
            category: MutatorCategory::Exception,
            description: indoc! {"
                Moves the statements of a `finally` clause after the `try` statement.

                They then run only if no exception, `return`, or other jump leaves the `try` statement. A test should
                take one of these ways, and check that the statements run.

                The mutator leaves out a `try` statement that always ends with a jump, such as a `return` in the block
                and in each `catch` clause. The moved statements never run there, and the `remove-finally` mutator makes
                the same change.
            "},
            original_example: indoc! {"
                <?php

                function import(Lock $lock, array $rows): void
                {
                    $lock->acquire();
                    try {
                        insert_rows($rows);
                    } catch (DatabaseException $exception) {
                        report($exception);
                    } finally {
                        $lock->release();
                    }
                }
            "},
            mutated_example: indoc! {"
                <?php

                function import(Lock $lock, array $rows): void
                {
                    $lock->acquire();
                    try {
                        insert_rows($rows);
                    } catch (DatabaseException $exception) {
                        report($exception);
                    } {
                        $lock->release();
                    }
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::Try]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let Node::Try(r#try) = node else {
            return;
        };

        let Some(finally) = &r#try.finally_clause else {
            return;
        };

        if is_empty(finally.block.statements.as_slice()) || is_always_left(r#try) {
            return;
        }

        let mut edits = Vec::with_capacity(3);
        if r#try.catch_clauses.is_empty() {
            edits.push(ctx.replace_token(r#try.r#try.span.to_end(r#try.block.left_brace.start), b""));
            edits.push(TextEdit::delete(r#try.block.right_brace.join(finally.block.left_brace)));
        } else {
            edits.push(ctx.replace_token(finally.r#finally.span.to_end(finally.block.left_brace.start), b""));
            if is_unbraced_body(ctx) {
                edits.push(TextEdit::insert(r#try.span().start.offset, "{ "));
                edits.push(TextEdit::insert(r#try.span().end.offset, " }"));
            }
        }

        ctx.propose_edits(edits);
    }
}

/// Determines whether the block and each `catch` clause of a `try` statement end with a jump.
fn is_always_left(r#try: &Try<'_>) -> bool {
    has_jump(r#try.block.statements.as_slice())
        && r#try.catch_clauses.iter().all(|clause| has_jump(clause.block.statements.as_slice()))
}

fn has_jump(statements: &[Statement<'_>]) -> bool {
    statements.iter().any(always_jumps)
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "inline-finally";

    #[test]
    fn the_statements_run_after_the_catch_clauses() {
        assert_mutants(
            CODE,
            "try { a(); } catch (A) { return; } finally { b(); }",
            &["try { a(); } catch (A) { return; } { b(); }"],
        );
        assert_mutants(
            CODE,
            "while ($a) try { a(); } catch (A) {} finally { b(); }",
            &["while ($a) { try { a(); } catch (A) {} { b(); } }"],
        );
    }

    #[test]
    fn a_try_without_catch_becomes_one_block() {
        assert_mutants(CODE, "if ($a) {} else try { a(); } finally { b(); }", &["if ($a) {} else { a();  b(); }"]);
    }

    #[test]
    fn a_clause_without_statements_is_left_out() {
        assert_mutants(CODE, "try { a(); } finally {}", &[]);
    }

    #[test]
    fn a_try_that_always_ends_with_a_jump_is_left_out() {
        assert_mutants(CODE, "function a() { try { return b(); } finally { c(); } }", &[]);
        assert_mutants(CODE, "function a() { try { return b(); } catch (A $e) { throw $e; } finally { c(); } }", &[]);
        assert_mutants(
            CODE,
            "function a() { try { if (b()) { return 1; } else { throw new E(); } } finally { c(); } }",
            &[],
        );
        assert_mutants(
            CODE,
            "function a() { try { if (b()) { return 1; } } finally { c(); } }",
            &["function a() { { if (b()) { return 1; }  c(); } }"],
        );
        assert_mutants(
            CODE,
            "function a() { try { return b(); } catch (A) {} finally { c(); } }",
            &["function a() { try { return b(); } catch (A) {} { c(); } }"],
        );
    }
}
