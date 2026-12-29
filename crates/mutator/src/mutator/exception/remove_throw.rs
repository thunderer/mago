use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::r#loop::is_only_exit;

#[derive(Debug, Clone, Copy)]
pub struct RemoveThrow;

impl Mutator for RemoveThrow {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-throw",
            category: MutatorCategory::Exception,
            description: indoc! {"
                Removes `throw` and keeps the exception object. The code makes the exception, but does not throw it, and
                goes on.

                If `throw` is a part of an expression, such as `$a ?? throw $b`, the object takes the place of its value.

                The mutator leaves out the only way out of an endless loop.
            "},
            original_example: indoc! {"
                <?php

                function set_age(User $user, int $age): void
                {
                    if ($age < 0) {
                        throw new InvalidArgumentException('The age is negative.');
                    }

                    $user->age = $age;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function set_age(User $user, int $age): void
                {
                    if ($age < 0) {
                        new InvalidArgumentException('The age is negative.');
                    }

                    $user->age = $age;
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::Throw]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let Node::Throw(throw) = node else {
            return;
        };

        if !is_only_exit(ctx, throw.span()) {
            ctx.propose_inner_expression(throw.span(), throw.exception);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "remove-throw";

    #[test]
    fn the_exception_stays_without_the_throw() {
        assert_mutants(CODE, "if ($a) { throw new E('b'); } c();", &["if ($a) { new E('b'); } c();"]);
        assert_mutants(CODE, "try { a(); } catch (E $b) { throw $b; }", &["try { a(); } catch (E $b) { $b; }"]);
    }

    #[test]
    fn the_exception_takes_the_place_of_a_throw_in_an_expression() {
        assert_mutants(CODE, "$a = $b ?? throw new E();", &["$a = $b ?? new E();"]);
        assert_mutants(CODE, "$a or throw E::b($a);", &["$a or E::b($a);"]);
        assert_mutants(
            CODE,
            "$a = match ($b) { 1 => 2, default => throw c() };",
            &["$a = match ($b) { 1 => 2, default => c() };"],
        );
    }

    /// A test that accepts any `Throwable` does not notice that PHP throws a `TypeError` in place of the exception.
    #[test]
    fn a_throw_that_php_replaces_with_a_type_error_is_changed() {
        assert_mutants(CODE, "function a(): never { throw new E(); }", &["function a(): never { new E(); }"]);
        assert_mutants(
            CODE,
            "function a(): ?int { return b() ?? throw new E(); }",
            &["function a(): ?int { return b() ?? new E(); }"],
        );
    }

    #[test]
    fn the_only_way_out_of_an_endless_loop_is_left_out() {
        assert_mutants(CODE, "while (true) { if (a()) { throw new E(); } }", &[]);
        assert_mutants(
            CODE,
            "while (true) { if (a()) { throw new E(); } if (b()) { break; } }",
            &["while (true) { if (a()) { new E(); } if (b()) { break; } }"],
        );
    }

    #[test]
    fn the_caller_of_a_generator_can_leave_a_loop_with_a_yield() {
        assert_mutants(
            CODE,
            "function a() { while (true) { if (b()) { throw new E(); } yield 1; } }",
            &["function a() { while (true) { if (b()) { new E(); } yield 1; } }"],
        );
    }
}
