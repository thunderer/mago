use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::exception::is_last_catch;
use crate::mutator::exception::is_rethrow;
use crate::mutator::exception::is_unreachable;

#[derive(Debug, Clone, Copy)]
pub struct RemoveCatch;

impl Mutator for RemoveCatch {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-catch",
            category: MutatorCategory::Exception,
            description: indoc! {"
                Removes a `catch` clause. The exception then goes to a later clause, or out of the `try` statement.

                The mutator needs another `catch` clause or a `finally` clause, because PHP does not compile a `try`
                without one of them.

                The mutator leaves out a clause that never runs, because the clauses before it catch the same
                exceptions. It also leaves out a last clause that only throws its exception again.
            "},
            original_example: indoc! {"
                <?php

                function load_page(string $url): string
                {
                    try {
                        return fetch($url);
                    } catch (TimeoutException) {
                        return 'The server is slow.';
                    } catch (NetworkException) {
                        return 'The server is down.';
                    }
                }
            "},
            mutated_example: indoc! {"
                <?php

                function load_page(string $url): string
                {
                    try {
                        return fetch($url);
                    } catch (NetworkException) {
                        return 'The server is down.';
                    }
                }
            "},
            needs_facts: true,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::TryCatchClause]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let (Node::TryCatchClause(clause), Some(Node::Try(r#try))) = (node, ctx.get_parent()) else {
            return;
        };

        if (r#try.catch_clauses.len() < 2 && r#try.finally_clause.is_none())
            || is_unreachable(ctx, r#try, clause)
            || (is_last_catch(r#try, clause) && is_rethrow(clause))
        {
            return;
        }

        let previous = r#try.catch_clauses.iter().take_while(|earlier| !std::ptr::eq(*earlier, clause)).last();
        let start = previous.map_or(r#try.block.span(), HasSpan::span).end;

        ctx.propose(clause.span().from_start(start), "");
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "remove-catch";

    #[test]
    fn each_of_several_clauses_goes_away() {
        assert_mutants(
            CODE,
            "try { a(); } catch (A) { b(); } catch (B) {}",
            &["try { a(); } catch (B) {}", "try { a(); } catch (A) { b(); }"],
        );
    }

    #[test]
    fn a_single_clause_goes_away_only_before_finally() {
        assert_mutants(CODE, "try { a(); } catch (A) { b(); }", &[]);
        assert_mutants(CODE, "try { a(); } catch (A) { b(); } finally { c(); }", &["try { a(); } finally { c(); }"]);
    }

    #[test]
    fn a_clause_that_never_runs_is_left_out() {
        assert_mutants(
            CODE,
            "try { a(); } catch (Exception) { b(); } catch (JsonException | RangeException) { c(); }",
            &["try { a(); } catch (JsonException | RangeException) { c(); }"],
        );
        assert_mutants(
            CODE,
            "try { a(); } catch (Exception) { b(); } catch (JsonException | Error) { c(); }",
            &["try { a(); } catch (JsonException | Error) { c(); }", "try { a(); } catch (Exception) { b(); }"],
        );
    }

    #[test]
    fn a_clause_that_throws_again_counts_only_before_another_one() {
        assert_mutants(
            CODE,
            "try { a(); } catch (A $e) { throw $e; } catch (B $e) { throw $e; }",
            &["try { a(); } catch (B $e) { throw $e; }"],
        );
        assert_mutants(
            CODE,
            "try { a(); } catch (A $e) { throw new B($e); } finally { b(); }",
            &["try { a(); } finally { b(); }"],
        );
    }
}
