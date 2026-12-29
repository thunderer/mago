use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::BinaryOperator;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Hint;
use mago_syntax::cst::Literal;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_syntax::cst::UnaryPrefixOperator;
use mago_syntax::token::GetPrecedence;
use mago_syntax::token::Precedence;

use crate::context::MutationContext;
use crate::facts::Kind;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::number::is_literal_number;
use crate::mutator::number::is_zero;
use crate::mutator::utils::get_return_hint;
use crate::mutator::utils::unwrap_parenthesized;

#[derive(Debug, Clone, Copy)]
pub struct NegateReturnedNumber;

impl Mutator for NegateReturnedNumber {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "negate-returned-number",
            category: MutatorCategory::Number,
            description: indoc! {"
                Changes the sign of a number that a function returns.

                A test that passes with the opposite number does not check the result of the function.

                The mutator changes a number in the code, such as `return 5`. With the types of the analyzer, it also
                changes each other expression that is always an integer or a float.

                The mutator leaves out a value that is always zero, because zero has no opposite. It leaves out a
                function that returns a boolean, because PHP turns both numbers into `true`, and a function with the
                return type `null`. It also leaves out `-$a`, and the values for which another mutator makes the same
                change: `0.5`, `-0.5`, and `$a <=> $b`.
            "},
            original_example: indoc! {"
                <?php

                function find_position(array $names, string $name): int
                {
                    foreach (array_values($names) as $position => $other) {
                        if ($other === $name) {
                            return $position;
                        }
                    }

                    return -1;
                }
            "},
            mutated_example: indoc! {"
                <?php

                function find_position(array $names, string $name): int
                {
                    foreach (array_values($names) as $position => $other) {
                        if ($other === $name) {
                            return $position;
                        }
                    }

                    return 1;
                }
            "},
            needs_facts: true,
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

        if get_return_hint(ctx).is_some_and(is_boolean) {
            return;
        }

        match unwrap_parenthesized(value) {
            Expression::UnaryPrefix(unary) if matches!(unary.operator, UnaryPrefixOperator::Negation(_)) => {
                if is_literal_number(unary.operand) && !is_zero(ctx, unary.operand) && !is_half(unary.operand) {
                    ctx.propose_operator(unary.operator.span().to_end(unary.operand.span().start), b"");
                }
            }
            number if is_number(ctx, number) && !is_zero(ctx, number) && !is_half(number) && !is_spaceship(number) => {
                let text = ctx.get_text(value.span());
                let negation = if needs_parentheses(value) || text.starts_with(b"-") {
                    [b"-(".as_slice(), text, b")"].concat()
                } else {
                    [b"-".as_slice(), text].concat()
                };

                ctx.propose_operator(value.span(), &negation);
            }
            _ => {}
        }
    }
}

/// Determines whether an expression is a number in the code, or the facts give it no other type.
fn is_number(ctx: &MutationContext<'_, '_>, expression: &Expression<'_>) -> bool {
    is_literal_number(expression)
        || ctx.facts.get_type(expression.span()).is_some_and(|r#type| {
            !r#type.kinds().is_empty()
                && r#type.kinds().iter().all(|kind| matches!(kind, Kind::Integer(..) | Kind::Float(_)))
        })
}

/// Determines whether a step of one turns the number into its opposite.
fn is_half(number: &Expression<'_>) -> bool {
    matches!(unwrap_parenthesized(number), Expression::Literal(Literal::Float(float)) if float.value.0 == 0.5)
}

const fn is_spaceship(expression: &Expression<'_>) -> bool {
    matches!(expression, Expression::Binary(binary) if matches!(binary.operator, BinaryOperator::Spaceship(_)))
}

/// Determines whether PHP turns each number into a boolean, or refuses it, for a declared type.
fn is_boolean(hint: &Hint<'_>) -> bool {
    match hint {
        Hint::Bool(_) | Hint::True(_) | Hint::False(_) | Hint::Null(_) => true,
        Hint::Nullable(nullable) => is_boolean(nullable.hint),
        Hint::Parenthesized(parenthesized) => is_boolean(parenthesized.hint),
        Hint::Union(union) => is_boolean(union.left) && is_boolean(union.right),
        _ => false,
    }
}

/// Determines whether a minus sign in front of an expression applies only to a part of it.
fn needs_parentheses(expression: &Expression<'_>) -> bool {
    match expression {
        Expression::Binary(binary) => binary.operator.precedence() <= Precedence::Unary,
        Expression::Assignment(_)
        | Expression::Conditional(_)
        | Expression::Construct(_)
        | Expression::Pipe(_)
        | Expression::Yield(_) => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use crate::facts::Kind;
    use crate::tests::assert_mutants;
    use crate::tests::facts::facts;

    const CODE: &str = "negate-returned-number";
    const UP: &str = "increment-number";
    const DOWN: &str = "decrement-number";

    #[test]
    fn a_returned_literal_changes_its_sign() {
        assert_mutants(CODE, "return 5;", &["return -5;"]);
        assert_mutants(CODE, "return 7.25;", &["return -7.25;"]);
        assert_mutants(CODE, "return-3;", &["return 3;"]);
        assert_mutants(CODE, "return (-3);", &["return (3);"]);
        assert_mutants(CODE, "f(5); $a = 5; return [5];", &[]);
    }

    #[test]
    fn an_expression_needs_the_type_of_a_number() {
        assert_mutants(CODE, "return $a;", &[]);
        facts().with_type("$a", &[Kind::ANY_INTEGER, Kind::Float(None)]).assert_mutants(
            CODE,
            "return $a;",
            &["return -$a;"],
        );
        facts().with_type("$a", &[Kind::ANY_INTEGER, Kind::Null]).assert_mutants(CODE, "return $a;", &[]);
        facts().with_type("$a", &[Kind::ANY_STRING]).assert_mutants(CODE, "return $a;", &[]);
    }

    #[test]
    fn the_minus_sign_applies_to_the_whole_value() {
        for (value, negation) in [
            ("$a * $b", "-($a * $b)"),
            ("($a + $b)", "-($a + $b)"),
            ("$a ** $b", "-$a ** $b"),
            ("$a ? $b : $c", "-($a ? $b : $c)"),
            ("$a = $b", "-($a = $b)"),
            ("--$a", "-(--$a)"),
            ("--$a ** $b", "-(--$a ** $b)"),
            ("f($a)", "-f($a)"),
        ] {
            facts().with_type(value, &[Kind::ANY_INTEGER]).with_type("$a + $b", &[Kind::ANY_INTEGER]).assert_mutants(
                CODE,
                &format!("return {value};"),
                &[&format!("return {negation};")],
            );
        }
    }

    #[test]
    fn zero_has_no_opposite() {
        assert_mutants(CODE, "return 0;", &[]);
        assert_mutants(CODE, "return -0.0;", &[]);
        facts().with_type("A::B", &[Kind::Integer(0, 0)]).assert_mutants(CODE, "return A::B;", &[]);
        facts().with_type("A::B", &[Kind::Integer(0, 1)]).assert_mutants(CODE, "return A::B;", &["return -A::B;"]);
    }

    #[test]
    fn a_boolean_function_returns_true_for_both_signs() {
        assert_mutants(CODE, "function f(): bool { return 1; }", &[]);
        assert_mutants(CODE, "function f(): ?bool { return 1; }", &[]);
        assert_mutants(CODE, "function f(): bool|int { return 1; }", &["function f(): bool|int { return -1; }"]);
    }

    #[test]
    fn no_other_mutator_makes_the_same_change() {
        assert_mutants(DOWN, "return 0.5;", &["return -0.5;"]);
        assert_mutants(UP, "return -0.5;", &["return 0.5;"]);
        assert_mutants(CODE, "return 0.5;", &[]);
        assert_mutants(CODE, "return -0.5;", &[]);

        let integers = || {
            facts()
                .with_type("$a", &[Kind::ANY_INTEGER])
                .with_type("-$a", &[Kind::ANY_INTEGER])
                .with_type("$a <=> $b", &[Kind::Integer(-1, 1)])
        };

        integers().assert_mutants(CODE, "return -$a;", &[]);
        integers().assert_mutants(CODE, "return $a <=> $b;", &[]);
    }
}
