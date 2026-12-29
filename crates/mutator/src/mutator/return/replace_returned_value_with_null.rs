use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Construct;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Hint;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_syntax::cst::Return;
use mago_text_edit::TextEdit;

use crate::context::MutationContext;
use crate::generator::is_function_like;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::r#return::has_yield;
use crate::mutator::r#return::returns_reference;
use crate::mutator::utils::get_boolean;
use crate::mutator::utils::get_return_hint;
use crate::mutator::utils::is_null;
use crate::mutator::utils::is_unbraced_body;
use crate::mutator::utils::unwrap_parenthesized;

#[derive(Debug, Clone, Copy)]
pub struct ReplaceReturnedValueWithNull;

impl Mutator for ReplaceReturnedValueWithNull {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "replace-returned-value-with-null",
            category: MutatorCategory::Return,
            description: indoc! {"
                Replaces a returned value with `null`.

                If the value does something, such as a call or `new`, its code still runs before `return null`. The
                mutant then changes only the result of the function, and a test should check this result.

                The mutator needs a function without a return type, or with one that allows `null`. With any other type,
                PHP throws a `TypeError`. A generator can return `null` with any type. The mutator leaves out a function
                that returns a reference, because `null` is not a variable. It also leaves out `true` and `false`,
                because `flip-boolean` changes them.
            "},
            original_example: indoc! {"
                <?php

                function find_user(Database $database, int $id): ?User
                {
                    return $database->find(User::class, $id);
                }
            "},
            mutated_example: indoc! {"
                <?php

                function find_user(Database $database, int $id): ?User
                {
                    $database->find(User::class, $id); return null;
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

        let Some(value) = r#return.value else {
            return;
        };

        if is_null(value)
            || get_boolean(unwrap_parenthesized(value)).is_some()
            || is_jump(value)
            || !is_null_allowed(ctx)
        {
            return;
        }

        if has_effect(Node::Expression(value)) {
            propose_null_after(ctx, r#return, value);
        } else {
            ctx.propose_operator(value.span(), b"null");
        }
    }
}

/// Determines whether the function around the current node can return `null`, and does not always do so.
fn is_null_allowed(ctx: &MutationContext<'_, '_>) -> bool {
    let function = ctx.parents().find(is_function_like);
    if function.is_some_and(returns_reference) {
        return false;
    }

    match get_return_hint(ctx) {
        None => true,
        Some(_) if function.is_some_and(has_yield) => true,
        Some(Hint::Null(_)) => false,
        Some(hint) => hint.contains_null(),
    }
}

/// Determines whether an expression never gives a value, so that the `return` around it never returns.
fn is_jump(value: &Expression<'_>) -> bool {
    matches!(
        unwrap_parenthesized(value),
        Expression::Throw(_) | Expression::Construct(Construct::Exit(_) | Construct::Die(_))
    )
}

/// Determines whether an expression runs other code, or changes a value. The body of a closure does not run here.
fn has_effect(node: Node<'_, '_>) -> bool {
    match node {
        Node::AnonymousClass(_)
        | Node::Assignment(_)
        | Node::Call(_)
        | Node::Clone(_)
        | Node::Instantiation(_)
        | Node::Pipe(_)
        | Node::ShellExecuteString(_)
        | Node::Throw(_)
        | Node::UnaryPostfix(_)
        | Node::Yield(_) => return true,
        Node::Construct(construct) if !matches!(construct, Construct::Empty(_) | Construct::Isset(_)) => return true,
        Node::UnaryPrefix(unary) if unary.operator.is_increment_or_decrement() => return true,
        node if is_function_like(&node) => return false,
        _ => {}
    }

    let mut has_effect_inside = false;
    node.visit_children(|child| has_effect_inside = has_effect_inside || has_effect(child));

    has_effect_inside
}

/// Turns `return $value;` into `$value; return null;`, in braces if the statement is the whole body of its parent.
fn propose_null_after(ctx: &mut MutationContext<'_, '_>, r#return: &Return<'_>, value: &Expression<'_>) {
    let keyword = r#return.r#return.span.to_end(value.span().start);
    let end = value.span().from_start(value.span().end);

    let edits = if is_unbraced_body(ctx) {
        let end = if r#return.terminator.is_semicolon() { end.join(r#return.terminator.span()) } else { end };

        vec![TextEdit::replace(keyword, "{ "), TextEdit::replace(end, "; return null; }")]
    } else {
        vec![ctx.replace_token(keyword, b""), TextEdit::replace(end, "; return null")]
    };

    ctx.propose_edits(edits);
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "replace-returned-value-with-null";

    fn assert_value(hint: &str, value: &str, expected: &[&str]) {
        let expected: Vec<_> = expected.iter().map(|body| format!("function a(){hint} {{ {body} }}")).collect();

        assert_mutants(
            CODE,
            &format!("function a(){hint} {{ return {value}; }}"),
            &expected.iter().map(String::as_str).collect::<Vec<_>>(),
        );
    }

    #[test]
    fn code_that_does_something_still_runs() {
        for value in [
            "b()",
            "(new B($c))",
            "$b->c()?->d",
            "$b . c()",
            "$b = 1",
            "$b++",
            "[b(), 1]",
            "$b |> c(...)",
            "clone $b",
            "include 'b.php'",
            "$b ?? throw new E()",
        ] {
            assert_value("", value, &[&format!("{value}; return null;")]);
        }
    }

    #[test]
    fn a_value_without_other_code_goes_away() {
        for value in ["$this", "$b->c", "[1, $b]", "-$b", "isset($b)", "fn() => b()", "function () { c(); }"] {
            assert_value("", value, &["return null;"]);
        }
    }

    #[test]
    fn the_return_type_must_allow_null() {
        for hint in [": ?B", ": B|null", ": mixed", ": (B&C)|null"] {
            assert_value(hint, "$b", &["return null;"]);
        }

        for hint in [": B", ": int|string", ": static", ": null"] {
            assert_value(hint, "$b", &[]);
        }
    }

    #[test]
    fn a_generator_returns_null_with_any_type() {
        assert_mutants(
            CODE,
            "function a(): Generator { yield 1; return $b; }",
            &["function a(): Generator { yield 1; return null; }"],
        );
    }

    #[test]
    fn the_same_result_is_left_out() {
        assert_value("", "null", &[]);
        assert_value("", "(\\NULL)", &[]);
        assert_value("", "throw new E()", &[]);
        assert_value("", "exit(1)", &[]);
    }

    #[test]
    fn a_boolean_is_left_to_the_mutator_that_flips_it() {
        assert_value("", "false", &[]);
        assert_value(": ?bool", "(TRUE)", &[]);
        assert_value("", "!$b", &["return null;"]);
    }

    #[test]
    fn a_function_that_returns_a_reference_is_left_out() {
        assert_mutants(CODE, "function &a() { return $b; }", &[]);
    }

    #[test]
    fn a_statement_without_braces_gets_them() {
        assert_mutants(
            CODE,
            "function a($b) { if ($b) return c(); else return $b; }",
            &[
                "function a($b) { if ($b) { c(); return null; } else return $b; }",
                "function a($b) { if ($b) return c(); else return null; }",
            ],
        );
    }

    #[test]
    fn a_closing_tag_still_ends_the_statement() {
        assert_mutants(CODE, "return a() ?>", &["a(); return null ?>"]);
        assert_mutants(CODE, "if ($a) return b() ?>", &["if ($a) { b(); return null; } ?>"]);
    }
}
