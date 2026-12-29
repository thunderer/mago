use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::AssignmentOperator;
use mago_syntax::cst::Expression;
use mago_syntax::cst::ForeachTarget;
use mago_syntax::cst::Hint;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_syntax::cst::UnaryPrefix;
use mago_syntax::cst::UnaryPrefixOperator;
use mago_syntax::cst::Variable;

use crate::context::MutationContext;
use crate::facts::Kind;
use crate::generator::is_function_like;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::utils::get_return_hint;
use crate::mutator::utils::get_type;
use crate::mutator::utils::is_condition;
use crate::mutator::utils::unwrap_parenthesized;

#[derive(Debug, Clone, Copy)]
pub struct RemoveCast;

impl Mutator for RemoveCast {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-cast",
            category: MutatorCategory::Type,
            description: indoc! {"
                Removes a cast, such as `(int)` or `(array)`, and keeps the value as it is.

                A test that passes without the cast does not use a value of another type.

                The mutator leaves out a cast that changes nothing: the value already has the type, or PHP makes the
                same conversion without the cast. A type from a docblock does not count, because PHP does not check
                it. The type `string` of a key of `foreach` does not count either, because PHP makes an integer of
                a key such as `'1'`. PHP makes the conversion for `(bool)` in a condition, for `(string)` in a
                concatenation or an output, and for some values that a function returns with a declared type. The
                mutator also leaves out `(void)`, which does not change the value.
            "},
            original_example: indoc! {"
                <?php

                function get_page(array $query): int
                {
                    return max(1, (int) $query['page']);
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_page(array $query): int
                {
                    return max(1, $query['page']);
                }
            "},
            needs_facts: true,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::UnaryPrefix]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let Node::UnaryPrefix(unary) = node else {
            return;
        };

        if !unary.operator.is_cast()
            || matches!(unary.operator, UnaryPrefixOperator::VoidCast(..))
            || is_repeated_by_context(ctx, unary)
        {
            return;
        }

        let operand = unwrap_parenthesized(unary.operand);
        let is_checked = !ctx.facts.is_type_from_docblock(operand.span()) && !is_string_of_loop_key(ctx, unary);
        let has_no_effect = is_checked
            && get_type(ctx, unary.operand).is_some_and(|r#type| {
                !r#type.kinds().is_empty()
                    && r#type.kinds().iter().all(|kind| {
                        is_result(&unary.operator, kind) || is_repeated_by_return(ctx, &unary.operator, kind)
                    })
            });

        if !has_no_effect {
            ctx.propose_operand(unary);
        }
    }
}

/// Determines whether a cast makes a string of the key of a `foreach` around it. Such a key can be an integer, also
/// if each key of the array was written as a string.
fn is_string_of_loop_key(ctx: &MutationContext<'_, '_>, unary: &UnaryPrefix<'_>) -> bool {
    let is_string_cast =
        matches!(unary.operator, UnaryPrefixOperator::StringCast(..) | UnaryPrefixOperator::BinaryCast(..));
    let Expression::Variable(Variable::Direct(variable)) = unwrap_parenthesized(unary.operand) else {
        return false;
    };

    is_string_cast
        && ctx.parents().take_while(|parent| !is_function_like(parent)).any(|parent| match parent {
            Node::Foreach(r#loop) => match &r#loop.target {
                ForeachTarget::KeyValue(target) => {
                    matches!(target.key, Expression::Variable(Variable::Direct(key)) if key.name == variable.name)
                }
                ForeachTarget::Value(_) => false,
            },
            _ => false,
        })
}

/// Determines whether a cast gives values of the kind, so that it does not change them.
const fn is_result(cast: &UnaryPrefixOperator<'_>, kind: &Kind) -> bool {
    match cast {
        UnaryPrefixOperator::ArrayCast(..) => matches!(kind, Kind::Array { .. }),
        UnaryPrefixOperator::BoolCast(..) | UnaryPrefixOperator::BooleanCast(..) => {
            matches!(kind, Kind::True | Kind::False)
        }
        UnaryPrefixOperator::DoubleCast(..)
        | UnaryPrefixOperator::FloatCast(..)
        | UnaryPrefixOperator::RealCast(..) => {
            matches!(kind, Kind::Float(_))
        }
        UnaryPrefixOperator::IntCast(..) | UnaryPrefixOperator::IntegerCast(..) => matches!(kind, Kind::Integer(..)),
        UnaryPrefixOperator::ObjectCast(..) => matches!(kind, Kind::Object(_) | Kind::Case(..)),
        UnaryPrefixOperator::BinaryCast(..) | UnaryPrefixOperator::StringCast(..) => {
            matches!(kind, Kind::Text(_) | Kind::String { .. })
        }
        UnaryPrefixOperator::UnsetCast(..) => matches!(kind, Kind::Null),
        _ => false,
    }
}

/// Determines whether the code around a cast converts each value as the cast does.
fn is_repeated_by_context(ctx: &MutationContext<'_, '_>, cast: &UnaryPrefix<'_>) -> bool {
    match cast.operator {
        UnaryPrefixOperator::BoolCast(..) | UnaryPrefixOperator::BooleanCast(..) => is_condition(ctx, cast.span()),
        UnaryPrefixOperator::BinaryCast(..) | UnaryPrefixOperator::StringCast(..) => match ctx.get_parent() {
            Some(Node::Echo(_) | Node::EchoTag(_) | Node::PrintConstruct(_)) => true,
            Some(Node::Binary(parent)) => parent.operator.is_concatenation(),
            Some(Node::Assignment(parent)) => matches!(parent.operator, AssignmentOperator::Concat(_)),
            _ => false,
        },
        _ => false,
    }
}

/// Determines whether the declared return type converts values of the kind as the cast does.
///
/// With `strict_types`, PHP converts only an integer to a float.
fn is_repeated_by_return(ctx: &MutationContext<'_, '_>, cast: &UnaryPrefixOperator<'_>, kind: &Kind) -> bool {
    if !matches!(ctx.get_parent(), Some(Node::Return(_))) {
        return false;
    }

    let hint = match get_return_hint(ctx) {
        Some(Hint::Nullable(nullable)) => nullable.hint,
        Some(hint) => hint,
        None => return false,
    };

    let is_boolean = matches!(kind, Kind::True | Kind::False);
    let is_number = matches!(kind, Kind::Integer(..) | Kind::Float(_));

    match (cast, hint) {
        (
            UnaryPrefixOperator::DoubleCast(..)
            | UnaryPrefixOperator::FloatCast(..)
            | UnaryPrefixOperator::RealCast(..),
            Hint::Float(_),
        ) => matches!(kind, Kind::Integer(..)) || (is_boolean && !ctx.has_strict_types()),
        (UnaryPrefixOperator::IntCast(..) | UnaryPrefixOperator::IntegerCast(..), Hint::Integer(_)) => {
            is_boolean && !ctx.has_strict_types()
        }
        (UnaryPrefixOperator::BoolCast(..) | UnaryPrefixOperator::BooleanCast(..), Hint::Bool(_)) => {
            (is_number || matches!(kind, Kind::Text(_) | Kind::String { .. })) && !ctx.has_strict_types()
        }
        (UnaryPrefixOperator::BinaryCast(..) | UnaryPrefixOperator::StringCast(..), Hint::String(_)) => {
            (is_number || is_boolean) && !ctx.has_strict_types()
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use crate::facts::Kind;
    use crate::tests::assert_mutants;
    use crate::tests::facts::facts;

    const CODE: &str = "remove-cast";

    #[test]
    fn each_cast_leaves_its_operand() {
        for cast in
            ["(array)", "(bool)", "(boolean)", "(int)", "(integer)", "(float)", "(double)", "(object)", "(string)"]
        {
            assert_mutants(CODE, &format!("f({cast} $a);"), &["f($a);"]);
        }

        assert_mutants(CODE, "f((binary) $a);", &["f($a);"]);
        assert_mutants(CODE, "(void) f();", &[]);
    }

    #[test]
    fn the_operand_keeps_its_tokens_and_its_grouping() {
        assert_mutants(CODE, "return(int)f();", &["return f();"]);
        assert_mutants(CODE, "$a = $b-(int)-$c;", &["$a = $b- -$c;"]);
        assert_mutants(CODE, "$a = (int) ($b + 1) * 2;", &["$a = ($b + 1) * 2;"]);
    }

    #[test]
    fn a_value_that_has_the_type_has_no_mutant() {
        for (cast, kinds) in [
            ("(array)", [Kind::EMPTY_ARRAY, Kind::ANY_ARRAY]),
            ("(bool)", [Kind::True, Kind::False]),
            ("(int)", [Kind::Integer(1, 1), Kind::ANY_INTEGER]),
            ("(float)", [Kind::Float(None), Kind::Float(Some(1.0))]),
            ("(object)", [Kind::Object(None), Kind::Case(mago_word::Word::new(b"A"), None)]),
            ("(string)", [Kind::text(b"a"), Kind::ANY_STRING]),
        ] {
            let code = format!("f({cast} $a);");

            facts().with_type("$a", &kinds).assert_mutants(CODE, &code, &[]);
            facts().with_type("$a", &[kinds[0], Kind::Null]).assert_mutants(CODE, &code, &["f($a);"]);
        }
    }

    #[test]
    fn a_type_from_a_docblock_does_not_make_the_cast_redundant() {
        facts().with_docblock_type("$a", &[Kind::ANY_STRING]).assert_mutants(CODE, "f((string) $a);", &["f($a);"]);
    }

    #[test]
    fn a_key_of_a_loop_can_be_an_integer_where_its_type_is_a_string() {
        let key = || facts().with_type("$key", &[Kind::ANY_STRING]);

        key().assert_mutants(
            CODE,
            "foreach ($a as $key => $b) { f((string) $key); }",
            &["foreach ($a as $key => $b) { f($key); }"],
        );
        key().assert_mutants(CODE, "foreach ($a as $b => $c) { f((string) $key); }", &[]);
        key().assert_mutants(CODE, "foreach ($a as $key => $b) { fn() => f((string) $key); }", &[]);
    }

    #[test]
    fn a_boolean_cast_in_a_condition_has_no_mutant() {
        for code in [
            "if ((bool) $a) {} elseif ((bool) $b) {}",
            "while ((bool) $a) {}",
            "do {} while ((bool) $a);",
            "$a = !(bool) $b;",
            "$a = (bool) $b && ((bool) $c);",
            "$a = (bool) $b ? 1 : 2;",
        ] {
            assert_mutants(CODE, code, &[]);
        }

        assert_mutants(CODE, "for (; (bool) $a, (bool) $b;) {}", &["for (; $a, (bool) $b;) {}"]);
        assert_mutants(CODE, "$a = (bool) $b ?: 1;", &["$a = $b ?: 1;"]);
        assert_mutants(CODE, "$a = $b ? (bool) $c : 2;", &["$a = $b ? $c : 2;"]);
        assert_mutants(CODE, "if ((int) $a) {}", &["if ($a) {}"]);
    }

    #[test]
    fn a_string_cast_in_a_text_has_no_mutant() {
        assert_mutants(CODE, "echo (string) $a, 'b' . (string) $c; $a .= (string) $b; print (string) $a;", &[]);
        assert_mutants(
            CODE,
            "$a = (string) $b; $a = 'b' . (int) $c;",
            &["$a = $b; $a = 'b' . (int) $c;", "$a = (string) $b; $a = 'b' . $c;"],
        );
    }

    #[test]
    fn a_return_type_that_converts_the_value_replaces_the_cast() {
        let integer = || facts().with_type("$a", &[Kind::ANY_INTEGER]);
        let text = |code: &str| code.replace("(string) ", "");

        for hint in ["string", "?string"] {
            integer().assert_mutants(CODE, &format!("function f($a): {hint} {{ return (string) $a; }}"), &[]);
        }

        for code in [
            "declare(strict_types=1); function f($a): string { return (string) $a; }",
            "function f($a): string|int { return (string) $a; }",
            "function f($a) { return (string) $a; }",
            "function f($a): string { return g((string) $a); }",
        ] {
            integer().assert_mutants(CODE, code, &[&text(code)]);
        }

        let code = "function f($a): string { return (string) $a; }";
        assert_mutants(CODE, code, &[&text(code)]);
    }

    #[test]
    fn strict_types_still_convert_an_integer_to_a_float() {
        let code = "declare(strict_types=1); function f($a): float { return (float) $a; }";

        facts().with_type("$a", &[Kind::ANY_INTEGER]).assert_mutants(CODE, code, &[]);
        facts().with_type("$a", &[Kind::True]).assert_mutants(CODE, code, &[&code.replace("(float) ", "")]);
    }
}
