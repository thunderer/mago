use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::exception::get_caught_types;
use crate::mutator::exception::get_earlier_types;
use crate::mutator::exception::is_caught;

#[derive(Debug, Clone, Copy)]
pub struct RemoveCatchType;

impl Mutator for RemoveCatchType {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-catch-type",
            category: MutatorCategory::Exception,
            description: indoc! {"
                Removes one exception class from a `catch` clause that has several of them. Each class gives one mutant.

                A test should throw each of the classes, because the clause then does not catch the removed one.

                The mutator leaves out a class if another class of the clause, or a clause before it, certainly catches
                the same exceptions.
            "},
            original_example: indoc! {"
                <?php

                function read_settings(string $json): array
                {
                    try {
                        return parse_settings($json);
                    } catch (JsonException | OutOfBoundsException) {
                        return [];
                    }
                }
            "},
            mutated_example: indoc! {"
                <?php

                function read_settings(string $json): array
                {
                    try {
                        return parse_settings($json);
                    } catch (OutOfBoundsException) {
                        return [];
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

        let types = get_caught_types(clause);
        let earlier = get_earlier_types(r#try, clause);
        for (index, r#type) in types.iter().enumerate() {
            let mut others = types.clone();
            others.remove(index);
            others.extend(&earlier);

            if ctx.resolved_names.resolve(*r#type).is_some_and(|name| is_caught(ctx, &others, name)) {
                continue;
            }

            let span = match (types.get(index + 1), index.checked_sub(1)) {
                (Some(next), _) => r#type.span().to_end(next.span().start),
                (None, Some(previous)) => r#type.span().from_start(types[previous].span().end),
                (None, None) => return,
            };

            ctx.propose(span, "");
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;
    use crate::tests::facts::facts;

    const CODE: &str = "remove-catch-type";

    #[test]
    fn each_type_gives_one_mutant() {
        assert_mutants(
            CODE,
            "try { a(); } catch (A | \\B\\C | D $e) {}",
            &[
                "try { a(); } catch (\\B\\C | D $e) {}",
                "try { a(); } catch (A | D $e) {}",
                "try { a(); } catch (A | \\B\\C $e) {}",
            ],
        );
    }

    #[test]
    fn a_single_type_is_left_out() {
        assert_mutants(CODE, "try { a(); } catch (A $e) {}", &[]);
    }

    #[test]
    fn a_type_that_another_type_covers_is_left_out() {
        assert_mutants(
            CODE,
            "try { a(); } catch (RangeException | LogicException | RuntimeException) {}",
            &[
                "try { a(); } catch (RangeException | RuntimeException) {}",
                "try { a(); } catch (RangeException | LogicException) {}",
            ],
        );
        assert_mutants(CODE, "try { a(); } catch (A | Throwable) {}", &["try { a(); } catch (A) {}"]);
        assert_mutants(CODE, "try { a(); } catch (A) {} catch (A | B) {}", &["try { a(); } catch (A) {} catch (A) {}"]);
    }

    #[test]
    fn the_facts_show_that_a_type_covers_another_one() {
        facts().with_parent("A", "B").assert_mutants(
            CODE,
            "try { a(); } catch (A | B) {}",
            &["try { a(); } catch (A) {}"],
        );
    }
}
