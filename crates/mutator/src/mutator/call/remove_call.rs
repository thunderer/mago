use indoc::indoc;

use mago_names::ResolvedNames;
use mago_span::HasSpan;
use mago_syntax::cst::Access;
use mago_syntax::cst::Call;
use mago_syntax::cst::ClassLikeConstantSelector;
use mago_syntax::cst::Expression;
use mago_syntax::cst::ExpressionStatement;
use mago_syntax::cst::FunctionCall;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_syntax::cst::UnaryPrefixOperator;

use crate::context::MutationContext;
use crate::context::get_global_name;
use crate::facts::Callee;
use crate::facts::Kind;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::utils::get_boolean;
use crate::mutator::utils::is_unbraced_body;
use crate::mutator::utils::unwrap_parenthesized;

/// The functions that freed a resource before PHP 8.0, and that do nothing since then.
const FUNCTIONS_WITHOUT_EFFECT: &[&str] = &[
    "curl_close",
    "curl_share_close",
    "imagedestroy",
    "openssl_free_key",
    "openssl_pkey_free",
    "openssl_x509_free",
    "shmop_close",
    "xml_parser_free",
];

/// The functions that load a class to see whether it exists.
const LOADING_FUNCTIONS: &[&str] = &["class_exists", "enum_exists", "interface_exists", "trait_exists"];

#[derive(Debug, Clone, Copy)]
pub struct RemoveCall;

impl Mutator for RemoveCall {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-call",
            category: MutatorCategory::Call,
            description: indoc! {"
                Removes a statement that is only a call of a function or a method.

                Nothing uses the result of such a call, so the code makes the call for its effect. A test that passes
                without the call does not check this effect.

                Some calls give no mutant, because the code does the same without them:

                - `assert()`, because PHP does not run it if `zend.assertions` is off, and the code must work without it.
                - A function that only computes a result, if the analyzer knows this.
                - A function that does nothing since PHP 8.0, such as `curl_close()`.
                - A call such as `class_exists(Name::class)`, if the file of the class has only declarations.
            "},
            original_example: indoc! {"
                <?php

                function register(User $user, Mailer $mailer): void
                {
                    $user->activate();
                    $mailer->welcome($user);
                }
            "},
            mutated_example: indoc! {"
                <?php

                function register(User $user, Mailer $mailer): void
                {
                    $user->activate();
                   \x20
                }
            "},
            needs_facts: true,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::ExpressionStatement]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let Node::ExpressionStatement(statement) = node else {
            return;
        };

        let Some(call) = get_call(statement) else {
            return;
        };

        if let Call::Function(function) = call
            && !has_effect(ctx, call, function)
        {
            return;
        }

        if statement.terminator.is_semicolon() && !is_unbraced_body(ctx) {
            ctx.propose(statement.span(), "");
        } else {
            ctx.propose(statement.span().to_end(statement.terminator.span().start), "");
        }
    }
}

/// Returns the call that is the whole statement, possibly with `@` in front of it.
fn get_call<'arena>(statement: &ExpressionStatement<'arena>) -> Option<&'arena Call<'arena>> {
    let mut expression = unwrap_parenthesized(statement.expression);
    while let Expression::UnaryPrefix(unary) = expression
        && matches!(unary.operator, UnaryPrefixOperator::ErrorControl(_))
    {
        expression = unwrap_parenthesized(unary.operand);
    }

    if let Expression::Call(call) = expression { Some(call) } else { None }
}

/// Determines whether the code can do something else without the call of a function whose result nothing uses.
fn has_effect<'arena>(ctx: &MutationContext<'_, 'arena>, call: &Call<'arena>, function: &FunctionCall<'arena>) -> bool {
    if ctx.is_function_named(function.function, FUNCTIONS_WITHOUT_EFFECT)
        || ctx.is_function_named(function.function, &["assert"])
    {
        return false;
    }

    if ctx.is_function_named(function.function, LOADING_FUNCTIONS) {
        return get_requested_class(ctx.resolved_names, function)
            .is_none_or(|class| !ctx.facts.loads_only_declarations(class));
    }

    !is_computation(ctx, call, function)
}

/// Determines whether a function only computes a result, and the call has no arguments that do more.
///
/// A function without a result has another purpose, such as to throw an exception.
fn is_computation<'arena>(
    ctx: &MutationContext<'_, 'arena>,
    call: &Call<'arena>,
    function: &FunctionCall<'arena>,
) -> bool {
    let Expression::Identifier(identifier) = unwrap_parenthesized(function.function) else {
        return false;
    };

    let has_result =
        ctx.facts.get_type(call.span()).is_some_and(|r#type| r#type.kinds().iter().any(|kind| *kind != Kind::Null));

    has_result
        && ctx
            .resolved_names
            .resolve(identifier)
            .is_some_and(|name| ctx.facts.is_pure(&Callee { name, fallback: ctx.get_global_name(identifier) }))
        && function.argument_list.arguments.iter().all(|argument| is_plain(argument.value()))
}

/// Determines whether PHP only reads a value to evaluate an expression.
fn is_plain(expression: &Expression<'_>) -> bool {
    match unwrap_parenthesized(expression) {
        Expression::Variable(_)
        | Expression::Literal(_)
        | Expression::ConstantAccess(_)
        | Expression::MagicConstant(_) => true,
        Expression::Access(Access::ClassConstant(access)) => {
            matches!(&access.constant, ClassLikeConstantSelector::Identifier(name) if name.value.eq_ignore_ascii_case(b"class"))
        }
        _ => false,
    }
}

/// Returns the name of the class that a call such as `class_exists(A::class)` tells PHP to load.
#[must_use]
pub fn get_requested_class<'arena>(
    resolved_names: &ResolvedNames<'arena>,
    call: &FunctionCall<'arena>,
) -> Option<&'arena [u8]> {
    let Expression::Identifier(function) = unwrap_parenthesized(call.function) else {
        return None;
    };

    let name = get_global_name(resolved_names, function);
    if !LOADING_FUNCTIONS.iter().any(|function| name.eq_ignore_ascii_case(function.as_bytes())) {
        return None;
    }

    let arguments = call.argument_list.arguments.iter().map(|argument| unwrap_parenthesized(argument.value()));
    let mut classes = arguments.filter(|argument| get_boolean(argument).is_none()).map(|argument| match argument {
        Expression::Access(Access::ClassConstant(access)) => match (access.class, &access.constant) {
            (Expression::Identifier(class), ClassLikeConstantSelector::Identifier(constant))
                if constant.value.eq_ignore_ascii_case(b"class") =>
            {
                resolved_names.resolve(class)
            }
            _ => None,
        },
        _ => None,
    });

    classes.next().flatten().filter(|_| classes.next().is_none())
}

#[cfg(test)]
mod tests {
    use mago_php_version::PHPVersion;
    use mago_span::Span;

    use crate::facts::Callee;
    use crate::facts::Facts;
    use crate::facts::Kind;
    use crate::facts::Type;
    use crate::tests::apply;
    use crate::tests::assert_mutants;
    use crate::tests::facts::facts;
    use crate::tests::generate_with_facts;
    use crate::tests::registry_of;

    const CODE: &str = "remove-call";

    /// The facts of a project whose functions are all pure, and whose calls all have the same type.
    #[derive(Debug)]
    struct PureFunctions(Kind);

    impl Facts for PureFunctions {
        fn get_type(&self, _expression: Span) -> Option<Type> {
            Some(Type::new(vec![self.0]))
        }

        fn is_pure(&self, _callee: &Callee<'_>) -> bool {
            true
        }
    }

    fn count_mutants(result: Kind, code: &str) -> usize {
        let code = format!("<?php {code}");
        let result =
            generate_with_facts(&registry_of(&[CODE]), PHPVersion::LATEST, "test.php", &code, &PureFunctions(result));

        apply(&code, &result).len()
    }

    #[test]
    fn a_statement_that_is_a_call_goes_away() {
        assert_mutants(CODE, "send($mail);", &[""]);
        assert_mutants(CODE, "$mailer->send($mail);", &[""]);
        assert_mutants(CODE, "$mailer?->send($mail);", &[""]);
        assert_mutants(CODE, "parent::send($mail);", &[""]);
        assert_mutants(CODE, "@unlink($path);", &[""]);
        assert_mutants(CODE, "$x = send($mail); return send($mail); $mailer->queue; new Mailer();", &[]);
    }

    #[test]
    fn a_body_without_braces_and_a_closing_tag_stay_valid() {
        assert_mutants(
            CODE,
            "if ($late) warn($user); else greet($user);",
            &["if ($late) ; else greet($user);", "if ($late) warn($user); else ;"],
        );
        assert_mutants(CODE, "render($page) ?><hr>", &["?><hr>"]);
    }

    #[test]
    fn a_function_that_has_no_effect_is_ignored() {
        assert_mutants(CODE, "assert($size > 0); \\assert($user instanceof User); curl_close($handle);", &[]);
        assert_mutants(CODE, "$check->assert($size); fclose($file);", &[" fclose($file);", "$check->assert($size); "]);
    }

    #[test]
    fn a_function_that_only_computes_a_result_is_ignored() {
        assert_eq!(count_mutants(Kind::ANY_STRING, "format($a, 2);"), 0);
        assert_eq!(count_mutants(Kind::ANY_STRING, "format(next_id());"), 1);
        assert_mutants(CODE, "format($a, 2);", &[""]);
    }

    #[test]
    fn a_pure_call_that_can_be_a_check_is_not_ignored() {
        assert_eq!(count_mutants(Kind::Null, "check_positive($a);"), 1);
        assert_eq!(count_mutants(Kind::ANY_STRING, "Check::text($a);"), 1);
    }

    #[test]
    fn a_request_to_load_only_declarations_is_ignored() {
        let plain = || facts().with_plain_files(&["App\\User"]);

        plain().assert_mutants(CODE, "class_exists(\\App\\User::class, true);", &[]);
        plain().assert_mutants(CODE, "class_exists(\\App\\Boot::class);", &[""]);
        plain().assert_mutants(CODE, "class_exists($name);", &[""]);
    }
}
