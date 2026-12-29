use indoc::indoc;

use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::cst::ArgumentList;
use mago_syntax::cst::BinaryOperator;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;
use mago_syntax::token::GetPrecedence;
use mago_syntax::token::Precedence;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::utils::get_argument;

/// The functions of the bcmath extension that `ReplaceBcmathFunction` replaces.
const REPLACED_BCMATH_FUNCTIONS: &[&str] = &[
    "bcadd", "bcsub", "bcmul", "bcdiv", "bcmod", "bcpow", "bcpowmod", "bcsqrt", "bccomp", "bcfloor", "bcceil",
    "bcround",
];

#[derive(Debug, Clone, Copy)]
pub struct ReplaceBcmathFunction;

impl Mutator for ReplaceBcmathFunction {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "replace-bcmath-function",
            category: MutatorCategory::Arithmetic,
            description: indoc! {"
                Replaces a function of the bcmath extension with the arithmetic of PHP, such as `bcadd()` with `+`.

                The new code works with integers and floats, so it is not exact for large numbers and for decimal
                fractions, and it ignores the scale. A test that passes has no number that needs the extension.

                The result keeps its type: a string, or an integer for `bccomp()`. The mutator leaves out `bcdivmod()`,
                because PHP has no operator that gives both results.
            "},
            original_example: indoc! {"
                <?php

                function get_total(string $price, string $tax): string
                {
                    return bcadd($price, $tax, 2);
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_total(string $price, string $tax): string
                {
                    return (string) ($price + $tax);
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::FunctionCall]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let Node::FunctionCall(call) = node else {
            return;
        };

        let Some(name) = REPLACED_BCMATH_FUNCTIONS.iter().find(|name| ctx.is_function_named(call.function, &[name]))
        else {
            return;
        };

        let span = call.span();
        let arguments = &call.argument_list;
        let operation = match *name {
            "bcadd" => get_operation(ctx, arguments, &BinaryOperator::Addition(span)),
            "bcsub" => get_operation(ctx, arguments, &BinaryOperator::Subtraction(span)),
            "bcmul" => get_operation(ctx, arguments, &BinaryOperator::Multiplication(span)),
            "bcdiv" => get_operation(ctx, arguments, &BinaryOperator::Division(span)),
            "bcmod" => get_operation(ctx, arguments, &BinaryOperator::Modulo(span)),
            "bcpow" => get_power(ctx, arguments, span),
            "bcpowmod" => {
                get_power(ctx, arguments, span).zip(get_argument(arguments, 2, "modulus")).map(|(power, modulus)| {
                    [&power, b" % ".as_slice(), &ctx.get_right_operand_text(modulus, Precedence::MulDivMod)].concat()
                })
            }
            "bccomp" => {
                let operator = BinaryOperator::Spaceship(span);
                if let Some(comparison) = get_operation(ctx, arguments, &operator) {
                    ctx.propose_operation(span, &comparison, operator.precedence());
                }

                return;
            }
            "bcsqrt" => get_call(ctx, arguments, "sqrt"),
            "bcfloor" => get_call(ctx, arguments, "floor"),
            "bcceil" => get_call(ctx, arguments, "ceil"),
            _ => get_call(ctx, arguments, "round"),
        };

        if let Some(operation) = operation {
            let is_call = operation.starts_with(b"\\");
            let (opening, closing): (&[u8], &[u8]) = if is_call { (b"(string) ", b"") } else { (b"(string) (", b")") };

            ctx.propose_operation(span, &[opening, &operation, closing].concat(), Precedence::Unary);
        }
    }
}

fn get_operation<'arena>(
    ctx: &MutationContext<'_, 'arena>,
    arguments: &ArgumentList<'arena>,
    operator: &BinaryOperator<'arena>,
) -> Option<Vec<u8>> {
    let lhs = get_argument(arguments, 0, "num1")?;
    let rhs = get_argument(arguments, 1, "num2")?;

    Some(ctx.get_operation_text(lhs, operator, rhs))
}

fn get_power<'arena>(
    ctx: &MutationContext<'_, 'arena>,
    arguments: &ArgumentList<'arena>,
    span: Span,
) -> Option<Vec<u8>> {
    let base = get_argument(arguments, 0, "num")?;
    let exponent = get_argument(arguments, 1, "exponent")?;

    Some(ctx.get_operation_text(base, &BinaryOperator::Exponentiation(span), exponent))
}

/// Returns a call of a function for floats.
///
/// The cast makes the call valid with `strict_types=1`, where these functions do not accept a string.
fn get_call<'arena>(
    ctx: &MutationContext<'_, 'arena>,
    arguments: &ArgumentList<'arena>,
    function: &str,
) -> Option<Vec<u8>> {
    let number = ctx.get_right_operand_text(get_argument(arguments, 0, "num")?, Precedence::Unary);
    let mut text = [b"\\", function.as_bytes(), b"((float) ", &number].concat();

    if function == "round" {
        let precision = get_argument(arguments, 1, "precision");
        if let Some(precision) = precision {
            text.extend_from_slice(&[b", ", ctx.get_text(precision.span())].concat());
        }

        if let Some(mode) = get_argument(arguments, 2, "mode") {
            let separator: &[u8] = if precision.is_some() { b", " } else { b", mode: " };

            text.extend_from_slice(&[separator, ctx.get_text(mode.span())].concat());
        }
    }

    text.push(b')');

    Some(text)
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "replace-bcmath-function";

    #[test]
    fn each_function_becomes_native_arithmetic_with_the_same_type() {
        for (call, expected) in [
            ("bcadd($b, $c, 2)", "(string) ($b + $c)"),
            ("bcsub($b, $c, 2)", "(string) ($b - $c)"),
            ("bcmul($b, $c, 2)", "(string) ($b * $c)"),
            ("bcdiv($b, $c, 2)", "(string) ($b / $c)"),
            ("bcmod($b, $c, 2)", "(string) ($b % $c)"),
            ("bcpow($b, $c, 2)", "(string) ($b ** $c)"),
            ("bcpowmod($b, $c, $d, 2)", "(string) ($b ** $c % $d)"),
            ("bcsqrt($b, 2)", "(string) \\sqrt((float) $b)"),
            ("bcfloor($b)", "(string) \\floor((float) $b)"),
            ("bcceil($b)", "(string) \\ceil((float) $b)"),
            ("bcround($b)", "(string) \\round((float) $b)"),
            ("bccomp($b, $c, 2)", "$b <=> $c"),
        ] {
            assert_mutants(CODE, &format!("$a = {call};"), &[&format!("$a = {expected};")]);
        }
    }

    #[test]
    fn a_rounding_keeps_its_precision_and_mode() {
        assert_mutants(CODE, "$a = bcround($b, 2, $c);", &["$a = (string) \\round((float) $b, 2, $c);"]);
        assert_mutants(CODE, "$a = bcround($b, mode: $c);", &["$a = (string) \\round((float) $b, mode: $c);"]);
    }

    #[test]
    fn named_arguments_go_to_their_side_of_the_operator() {
        assert_mutants(CODE, "$a = bcsub(num2: $b, num1: $c);", &["$a = (string) ($c - $b);"]);
        assert_mutants(CODE, "$a = bcpow(exponent: $b, num: $c);", &["$a = (string) ($c ** $b);"]);
    }

    #[test]
    fn the_operands_keep_their_grouping() {
        assert_mutants(CODE, "$a = bcmul($b + 1, $c ?: 1);", &["$a = (string) (($b + 1) * ($c ?: 1));"]);
        assert_mutants(CODE, "$a = bcpowmod(-$b, $c, $d * 2);", &["$a = (string) ((-$b) ** $c % ($d * 2));"]);
        assert_mutants(CODE, "$a = bcsqrt($b . '0');", &["$a = (string) \\sqrt((float) ($b . '0'));"]);
    }

    #[test]
    fn the_result_keeps_its_place_in_the_code_around_it() {
        assert_mutants(CODE, "$a = bccomp($b, $c) > 0;", &["$a = ($b <=> $c) > 0;"]);
        assert_mutants(CODE, "$a = bcadd($b, $c)[0];", &["$a = ((string) ($b + $c))[0];"]);
    }

    #[test]
    fn a_call_without_a_native_form_has_no_mutant() {
        assert_mutants(
            CODE,
            "$a = bcdivmod($b, $c); bcscale(2); $a = bcadd(...$b); $a = bcadd(...); $a = $b->bcadd($c, $d);",
            &[],
        );
    }
}
