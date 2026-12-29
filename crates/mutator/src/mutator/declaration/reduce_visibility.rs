use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::ClassLikeMemberSequenceExt;
use mago_syntax::cst::Method;
use mago_syntax::cst::Modifier;
use mago_syntax::cst::ModifierSequenceExt;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_text_edit::TextEdit;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::utils::get_enclosing_class;

/// The methods that PHP calls itself, from the place where the code uses the object.
const MAGIC_METHODS: [&str; 17] = [
    "__call",
    "__callStatic",
    "__clone",
    "__construct",
    "__debugInfo",
    "__destruct",
    "__get",
    "__invoke",
    "__isset",
    "__serialize",
    "__set",
    "__set_state",
    "__sleep",
    "__toString",
    "__unserialize",
    "__unset",
    "__wakeup",
];

#[derive(Debug, Clone, Copy)]
pub struct ReduceVisibility;

impl Mutator for ReduceVisibility {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "reduce-visibility",
            category: MutatorCategory::Declaration,
            description: indoc! {"
                Makes a public method protected, and a protected method private.

                If all tests pass, no test calls the method from outside its class, or from a child class. The method
                then has a wider visibility than it needs, or a test is missing.

                The mutator leaves out a method that a parent class, an interface, or a trait requires with its
                visibility, and the magic methods, because PHP calls them itself. A protected method stays as it is if
                it is final, or if its class has no child classes, because `private` then makes no difference.
            "},
            original_example: indoc! {"
                <?php

                class Cart
                {
                    public function getTotal(): int
                    {
                        return 0;
                    }
                }
            "},
            mutated_example: indoc! {"
                <?php

                class Cart
                {
                    protected function getTotal(): int
                    {
                        return 0;
                    }
                }
            "},
            needs_facts: true,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::Method]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let Node::Method(method) = node else {
            return;
        };

        if is_magic(method) {
            return;
        }

        let Some(class) = get_class_like(ctx) else {
            return;
        };

        match method.modifiers.get_first_read_visibility() {
            Some(Modifier::Public(keyword)) => {
                ctx.propose_visibility(
                    TextEdit::replace(keyword.span, "protected"),
                    class.has_parent || class.has_interface,
                );
            }
            Some(Modifier::Protected(keyword)) if class.can_have_children && !method.modifiers.contains_final() => {
                ctx.propose_visibility(TextEdit::replace(keyword.span, "private"), class.has_parent);
            }
            None => {
                let start = method.modifiers.first().map_or(method.function.span, HasSpan::span).start;

                ctx.propose_visibility(
                    TextEdit::insert(start.offset, "protected "),
                    class.has_parent || class.has_interface,
                );
            }
            _ => {}
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct ClassLike {
    can_have_children: bool,
    /// Whether a parent class or a trait can declare the same methods.
    has_parent: bool,
    has_interface: bool,
}

/// Returns the class-like that declares the current node, a method.
fn get_class_like(ctx: &MutationContext<'_, '_>) -> Option<ClassLike> {
    ctx.parents().find_map(|node| match node {
        Node::AnonymousClass(class) => Some(ClassLike {
            can_have_children: false,
            has_parent: class.extends.is_some() || class.members.contains_trait_uses(),
            has_interface: class.implements.is_some(),
        }),
        Node::Class(class) => Some(ClassLike {
            can_have_children: !class.modifiers.contains_final() && !is_childless(ctx),
            has_parent: class.extends.is_some() || class.members.contains_trait_uses(),
            has_interface: class.implements.is_some(),
        }),
        Node::Enum(r#enum) => Some(ClassLike {
            can_have_children: false,
            has_parent: r#enum.members.contains_trait_uses(),
            has_interface: r#enum.implements.is_some(),
        }),
        Node::Trait(_) => Some(ClassLike { can_have_children: true, has_parent: true, has_interface: true }),
        _ => None,
    })
}

/// Determines whether the class around the current node certainly has no child class.
fn is_childless(ctx: &MutationContext<'_, '_>) -> bool {
    get_enclosing_class(ctx).is_some_and(|class| ctx.facts.has_child_class(class.as_bytes()) == Some(false))
}

fn is_magic(method: &Method<'_>) -> bool {
    MAGIC_METHODS.iter().any(|name| method.name.value.eq_ignore_ascii_case(name.as_bytes()))
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;
    use crate::tests::facts::facts;
    use crate::tests::generate_only;

    const CODE: &str = "reduce-visibility";

    #[test]
    fn each_visibility_becomes_the_next_narrower_one() {
        assert_mutants(CODE, "class A { public function b() {} }", &["class A { protected function b() {} }"]);
        assert_mutants(CODE, "class A { protected function b() {} }", &["class A { private function b() {} }"]);
        assert_mutants(CODE, "class A { private function b() {} }", &[]);
    }

    #[test]
    fn a_method_without_a_visibility_is_public() {
        assert_mutants(
            CODE,
            "class A { #[C] final static function b() {} }",
            &["class A { #[C] protected final static function b() {} }"],
        );
    }

    #[test]
    fn a_method_that_php_calls_has_no_mutant() {
        assert_mutants(
            CODE,
            "class A { public function __CONSTRUCT() {} function __get($a) {} protected function __clone() {} }",
            &[],
        );
        assert_mutants(CODE, "class A { function __b() {} }", &["class A { protected function __b() {} }"]);
    }

    #[test]
    fn a_protected_method_that_no_child_class_can_use_has_no_mutant() {
        let code = "class A { protected function b() {} }";

        assert_mutants(CODE, "final class A { protected function b() {} }", &[]);
        assert_mutants(CODE, "class A { final protected function b() {} }", &[]);
        assert_mutants(CODE, "enum A { protected function b() {} }", &[]);
        assert_mutants(CODE, "new class { protected function b() {} };", &[]);
        facts().with_child_class("A", false).assert_mutants(CODE, code, &[]);
        facts().with_child_class("A", true).assert_mutants(CODE, code, &["class A { private function b() {} }"]);
        facts().with_child_class("A", false).assert_mutants(
            CODE,
            "class A { public function b() {} }",
            &["class A { protected function b() {} }"],
        );
    }

    #[test]
    fn a_method_that_another_declaration_can_require_waits_for_the_hierarchy() {
        for (code, expected) in [
            ("class A extends B { public function c() {} }", 1),
            ("class A implements B { public function c() {} }", 1),
            ("class A { use B; function c() {} }", 1),
            ("enum A implements B { public function c() {} }", 1),
            ("trait A { public function c() {} }", 1),
            ("class A extends B { protected function c() {} }", 1),
            ("trait A { protected function c() {} }", 1),
            ("interface A { public function c(); }", 0),
            ("abstract class A { abstract protected function c(); }", 0),
        ] {
            let result = generate_only(CODE, &format!("<?php {code}"));

            assert_eq!((result.mutants.len(), result.unchecked.len()), (0, expected), "{code}");
        }
    }

    #[test]
    fn an_interface_does_not_need_a_protected_method() {
        assert_mutants(
            CODE,
            "class A implements B { protected function c() {} }",
            &["class A implements B { private function c() {} }"],
        );
    }
}
