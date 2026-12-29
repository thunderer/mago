use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_text_edit::TextEdit;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::statement::is_empty;

#[derive(Debug, Clone, Copy)]
pub struct RemoveFinally;

impl Mutator for RemoveFinally {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-finally",
            category: MutatorCategory::Exception,
            description: indoc! {"
                Removes a `finally` clause with its statements, so that they never run.

                PHP does not compile a `try` without a `catch` or a `finally` clause. If the statement has no `catch`
                clause, only the block after `try` stays.

                The mutator leaves out a clause without statements. The `inline-finally` mutator makes a smaller change:
                the statements still run if no exception and no jump leaves the `try` statement.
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

        let Some(clause) = &r#try.finally_clause else {
            return;
        };

        if is_empty(clause.block.statements.as_slice()) {
            return;
        }

        let mut edits = Vec::with_capacity(2);
        let previous = match r#try.catch_clauses.last() {
            Some(catch) => catch.span(),
            None => {
                edits.push(ctx.replace_token(r#try.r#try.span.to_end(r#try.block.left_brace.start), b""));

                r#try.block.span()
            }
        };

        edits.push(TextEdit::delete(clause.span().from_start(previous.end)));
        ctx.propose_edits(edits);
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "remove-finally";

    #[test]
    fn the_clause_goes_away_after_catch() {
        assert_mutants(CODE, "try { a(); } catch (A) { b(); } finally { c(); }", &["try { a(); } catch (A) { b(); }"]);
    }

    #[test]
    fn a_try_without_catch_becomes_a_block() {
        assert_mutants(CODE, "try { a(); } finally { b(); }", &["{ a(); }"]);
        assert_mutants(CODE, "if ($a) {} else try { a(); } finally { b(); }", &["if ($a) {} else { a(); }"]);
    }

    #[test]
    fn a_clause_without_statements_is_left_out() {
        assert_mutants(CODE, "try { a(); } catch (A) {} finally { ; {} }", &[]);
    }
}
