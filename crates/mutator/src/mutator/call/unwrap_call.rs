use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Argument;
use mago_syntax::cst::Call;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::facts::Callee;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::call::Invocation;
use crate::mutator::utils::unwrap_parenthesized;

#[derive(Debug, Clone, Copy)]
pub struct UnwrapCall;

impl Mutator for UnwrapCall {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "unwrap-call",
            category: MutatorCategory::Call,
            description: indoc! {"
                Replaces a call of a function of PHP with one of its arguments.

                A test that passes with the argument in the place of the call does not check what the call does to its
                input.

                The mutator needs the types of the analyzer. It changes only the functions that PHP and its extensions
                declare, and not the functions and methods of the project. An argument fits if it has the kind of
                value that the call gives at this place, or if the function declares such a type for its parameter.
                The code around the call then still gets what it expects. A value that is written in the code, such
                as `'a'`, is used only if no other argument fits. A call whose result is not used gives no mutant.
            "},
            original_example: indoc! {"
                <?php

                function get_slug(string $title): string
                {
                    return strtolower(trim($title));
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_slug(string $title): string
                {
                    return strtolower($title);
                }
            "},
            needs_facts: true,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::Call]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let Node::Call(call) = node else {
            return;
        };

        if matches!(ctx.get_parent(), Some(Node::ExpressionStatement(_))) {
            return;
        }

        for argument in get_unwrapped_arguments(ctx, call) {
            ctx.propose_inner_expression(call.span(), argument);
        }
    }
}

/// Returns the arguments that can take the place of a call of a function of PHP.
///
/// An argument fits if it has the kind of value that the call gives, or if the function declares such a type for its
/// parameter. A value that is written in the code, such as `'a'` or `2 * 3`, is used only if no other argument fits.
/// Two arguments with the same text count once.
fn get_unwrapped_arguments<'arena>(
    ctx: &MutationContext<'_, 'arena>,
    call: &Call<'arena>,
) -> Vec<&'arena Expression<'arena>> {
    if !is_built_in(ctx, call) {
        return Vec::new();
    }

    let Some(result) = ctx.facts.get_type(call.span()) else {
        return Vec::new();
    };

    let invocation = Invocation::find(ctx, call);
    let fits = |index: usize, value: &Expression<'arena>| {
        let has_kind = ctx.facts.get_type(value.span()).is_some_and(|r#type| r#type.is_kind_of(&result));
        let takes_kind = || {
            let parameter = invocation.as_ref()?.get_parameter(index).filter(|parameter| !parameter.is_by_reference)?;

            Some(parameter.r#type.as_ref()?.is_kind_of(&result))
        };

        has_kind || takes_kind() == Some(true)
    };

    let mut values: Vec<&'arena Expression<'arena>> = Vec::new();
    let mut literals: Vec<&'arena Expression<'arena>> = Vec::new();
    for (index, argument) in call.get_argument_list().arguments.iter().enumerate() {
        let value = argument.value();
        let is_unpacked = matches!(argument, Argument::Positional(argument) if argument.ellipsis.is_some());
        let is_repeated =
            values.iter().chain(&literals).any(|other| ctx.get_text(other.span()) == ctx.get_text(value.span()));

        if is_unpacked || is_repeated || !fits(index, value) {
            continue;
        }

        if is_written_value(value) {
            literals.push(value);
        } else {
            values.push(value);
        }
    }

    if values.is_empty() { literals } else { values }
}

/// Determines whether a call names a function that PHP or one of its extensions declares.
fn is_built_in(ctx: &MutationContext<'_, '_>, call: &Call<'_>) -> bool {
    let Call::Function(call) = call else {
        return false;
    };

    let Expression::Identifier(identifier) = unwrap_parenthesized(call.function) else {
        return false;
    };

    ctx.resolved_names
        .resolve(identifier)
        .is_some_and(|name| ctx.facts.is_built_in(&Callee { name, fallback: ctx.get_global_name(identifier) }))
}

/// Determines whether an expression has only literals, so that the code shows its value.
fn is_written_value(expression: &Expression<'_>) -> bool {
    match unwrap_parenthesized(expression) {
        Expression::Literal(_) => true,
        Expression::Binary(binary) => is_written_value(binary.lhs) && is_written_value(binary.rhs),
        Expression::UnaryPrefix(unary) => is_written_value(unary.operand),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use crate::facts::Kind;
    use crate::facts::Parameter;
    use crate::facts::Type;
    use crate::tests::assert_mutants;
    use crate::tests::facts::facts;
    use crate::tests::facts::required;

    const CODE: &str = "unwrap-call";

    #[test]
    fn an_argument_of_the_kind_of_the_result_takes_the_place_of_the_call() {
        let strings = || facts().with_type("trim($a)", &[Kind::ANY_STRING]).with_type("$a", &[Kind::ANY_STRING]);

        strings().assert_mutants(CODE, "f(trim($a));", &["f($a);"]);
        strings().with_type("\\trim($a)", &[Kind::ANY_STRING]).assert_mutants(CODE, "f(\\trim($a));", &["f($a);"]);
        strings().with_type("trim(string: $a)", &[Kind::ANY_STRING]).assert_mutants(
            CODE,
            "f(trim(string: $a));",
            &["f($a);"],
        );
    }

    #[test]
    fn a_function_or_a_method_of_the_project_is_ignored() {
        let strings = || facts().with_type("$a", &[Kind::ANY_STRING]);

        strings().with_type("g($a)", &[Kind::ANY_STRING]).assert_mutants(CODE, "f(g($a));", &["f($a);"]);
        strings().with_type("g($a)", &[Kind::ANY_STRING]).with_project_function("g").assert_mutants(
            CODE,
            "f(g($a));",
            &[],
        );
        strings().with_type("$b->g($a)", &[Kind::ANY_STRING]).assert_mutants(CODE, "f($b->g($a));", &[]);
        strings().with_type("B::g($a)", &[Kind::ANY_STRING]).assert_mutants(CODE, "f(B::g($a));", &[]);
        strings().with_type("$g($a)", &[Kind::ANY_STRING]).assert_mutants(CODE, "f($g($a));", &[]);
    }

    #[test]
    fn each_fitting_argument_gives_one_mutant() {
        facts()
            .with_type("array_merge($a, $b, $a)", &[Kind::ANY_ARRAY])
            .with_type("$a", &[Kind::ANY_ARRAY])
            .with_type("$b", &[Kind::ANY_ARRAY])
            .assert_mutants(CODE, "f(array_merge($a, $b, $a));", &["f($a);", "f($b);"]);
    }

    #[test]
    fn an_argument_of_another_kind_is_ignored() {
        facts()
            .with_type("substr($a, $b)", &[Kind::ANY_STRING])
            .with_type("$a", &[Kind::ANY_STRING])
            .with_type("$b", &[Kind::ANY_INTEGER])
            .assert_mutants(CODE, "f(substr($a, $b));", &["f($a);"]);
        facts().with_type("count($a)", &[Kind::ANY_INTEGER]).with_type("$a", &[Kind::ANY_ARRAY]).assert_mutants(
            CODE,
            "f(count($a));",
            &[],
        );
        facts()
            .with_type("g($a)", &[Kind::ANY_STRING])
            .with_type("$a", &[Kind::ANY_STRING, Kind::Null])
            .assert_mutants(CODE, "f(g($a));", &[]);
    }

    #[test]
    fn a_written_value_is_used_only_if_no_other_argument_fits() {
        let strings = || facts().with_type("'a'", &[Kind::text(b"a")]).with_type("$c", &[Kind::ANY_STRING]);

        strings()
            .with_type("str_replace('a', B, $c)", &[Kind::ANY_STRING])
            .with_type("B", &[Kind::ANY_STRING])
            .assert_mutants(CODE, "f(str_replace('a', B, $c));", &["f($c);", "f(B);"]);
        strings()
            .with_type("str_repeat('a', $n)", &[Kind::ANY_STRING])
            .with_type("$n", &[Kind::ANY_INTEGER])
            .assert_mutants(CODE, "f(str_repeat('a', $n));", &["f('a');"]);
    }

    #[test]
    fn the_declared_type_of_a_parameter_is_enough() {
        let text = Parameter { r#type: Some(Type::new(vec![Kind::ANY_STRING])), ..required("string") };
        let result = Parameter { is_by_reference: true, ..text.clone() };
        let trim = || facts().with_type("trim($a)", &[Kind::ANY_STRING]).with_parameters("trim", vec![text.clone()]);

        trim().assert_mutants(CODE, "f(trim($a));", &["f($a);"]);
        trim().with_type("$a", &[Kind::ANY_STRING, Kind::Null]).assert_mutants(CODE, "f(trim($a));", &["f($a);"]);
        facts().with_type("g($a)", &[Kind::ANY_STRING]).with_parameters("g", vec![result]).assert_mutants(
            CODE,
            "f(g($a));",
            &[],
        );
    }

    #[test]
    fn an_unpacked_argument_is_ignored() {
        facts().with_type("array_merge(...$a)", &[Kind::ANY_ARRAY]).with_type("$a", &[Kind::ANY_ARRAY]).assert_mutants(
            CODE,
            "f(array_merge(...$a));",
            &[],
        );
    }

    #[test]
    fn a_call_without_a_used_result_is_ignored() {
        facts().with_type("trim($a)", &[Kind::ANY_STRING]).with_type("$a", &[Kind::ANY_STRING]).assert_mutants(
            CODE,
            "trim($a);",
            &[],
        );
    }

    #[test]
    fn a_call_without_known_types_is_ignored() {
        assert_mutants(CODE, "f(trim($a));", &[]);
        facts().with_type("$a", &[Kind::ANY_STRING]).assert_mutants(CODE, "f(trim($a));", &[]);
    }

    #[test]
    fn the_argument_keeps_its_meaning_in_the_place_of_the_call() {
        facts()
            .with_type("trim($a ?: $b)", &[Kind::ANY_STRING])
            .with_type("$a ?: $b", &[Kind::ANY_STRING])
            .assert_mutants(CODE, "f(trim($a ?: $b) . $c);", &["f(($a ?: $b) . $c);"]);
    }
}
