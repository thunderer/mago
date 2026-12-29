use indoc::indoc;

use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::facts::Kind;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::r#type::is_coalesce;
use crate::mutator::utils::get_type;
use crate::mutator::utils::get_variable_name;
use crate::mutator::utils::unwrap_parenthesized;

#[derive(Debug, Clone, Copy)]
pub struct RemoveNullSafe;

impl Mutator for RemoveNullSafe {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-null-safe",
            category: MutatorCategory::Type,
            description: indoc! {"
                Replaces `?->` with `->` in a method call or a property access.

                For `null`, a method call then throws an error, and a property access reports a warning. A test that
                does not use `null` does not see the difference.

                The mutator leaves out an object that is never `null`. It also leaves out a property that `isset()`,
                `empty()`, or `??` reads, because they accept a property of `null` without a warning.
            "},
            original_example: indoc! {"
                <?php

                function get_city(?Address $address): ?string
                {
                    return $address?->getCity();
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_city(?Address $address): ?string
                {
                    return $address->getCity();
                }
            "},
            needs_facts: true,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::NullSafeMethodCall, NodeKind::NullSafePropertyAccess]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let (object, operator) = match node {
            Node::NullSafeMethodCall(call) => (call.object, call.question_mark_arrow),
            Node::NullSafePropertyAccess(access) if !is_read_without_warning(ctx, access.span()) => {
                (access.object, access.question_mark_arrow)
            }
            _ => return,
        };

        if can_be_null(ctx, object) {
            ctx.propose(operator, "->");
        }
    }
}

fn can_be_null(ctx: &MutationContext<'_, '_>, object: &Expression<'_>) -> bool {
    let is_object = matches!(
        unwrap_parenthesized(object),
        Expression::AnonymousClass(_) | Expression::Clone(_) | Expression::Instantiation(_)
    );

    !is_object
        && get_variable_name(object) != Some(b"$this".as_slice())
        && get_type(ctx, object).is_none_or(|r#type| r#type.accepts(Kind::Null))
}

/// Determines whether `isset()`, `empty()`, or `??` reads the property at `span`, or a property or an element of it.
fn is_read_without_warning(ctx: &MutationContext<'_, '_>, span: Span) -> bool {
    let mut current = span;

    for node in ctx.parents() {
        let base = match node {
            Node::ArrayAccess(access) => access.array.span(),
            Node::NullSafePropertyAccess(access) => access.object.span(),
            Node::PropertyAccess(access) => access.object.span(),
            Node::Binary(binary) => return is_coalesce(binary) && current.is_before(&binary.operator.span()),
            Node::EmptyConstruct(_) | Node::IssetConstruct(_) => return true,
            _ => return false,
        };

        if !base.contains(&current.start) {
            return false;
        }

        current = node.span();
    }

    false
}

#[cfg(test)]
mod tests {
    use crate::facts::Kind;
    use crate::tests::assert_mutants;
    use crate::tests::facts::facts;

    const CODE: &str = "remove-null-safe";

    #[test]
    fn each_operator_of_a_chain_has_its_own_mutant() {
        assert_mutants(CODE, "$a?->b()?->c;", &["$a->b()?->c;", "$a?->b()->c;"]);
    }

    #[test]
    fn an_object_that_is_never_null_has_no_mutant() {
        assert_mutants(CODE, "$this?->a(); (new A())?->b; (clone $a)?->b();", &[]);
        facts().with_type("$a", &[Kind::Object(None)]).assert_mutants(CODE, "$a?->b();", &[]);
        facts().with_type("$a", &[Kind::Object(None), Kind::Null]).assert_mutants(CODE, "$a?->b();", &["$a->b();"]);
    }

    #[test]
    fn a_property_that_php_reads_without_a_warning_has_no_mutant() {
        for code in ["$a?->b ?? 1;", "$a?->b->c['d'] ?? 1;", "isset($a?->b);", "empty($a?->b['c']);"] {
            assert_mutants(CODE, code, &[]);
        }

        assert_mutants(CODE, "$a?->b() ?? 1;", &["$a->b() ?? 1;"]);
        assert_mutants(CODE, "$a?->b->c() ?? 1;", &["$a->b->c() ?? 1;"]);
        assert_mutants(CODE, "$a ?? $b?->c;", &["$a ?? $b->c;"]);
        assert_mutants(CODE, "$a[$b?->c] ?? 1;", &["$a[$b->c] ?? 1;"]);
    }
}
