use indoc::indoc;

use mago_php_version::PHPVersion;
use mago_span::HasSpan;
use mago_syntax::cst::Argument;
use mago_syntax::cst::Expression;
use mago_syntax::cst::FunctionCall;
use mago_syntax::cst::Literal;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::string::get_known_text;
use crate::mutator::utils::get_argument;
use crate::mutator::utils::is_null;
use crate::mutator::utils::propose_function;
use crate::mutator::utils::unwrap_parenthesized;

/// The names of each parameter in the function of the mbstring extension and in the single-byte function.
type Parameters = &'static [(&'static str, &'static str)];

const TEXT: Parameters = &[("string", "string")];
const TRIMMED: Parameters = &[("string", "string"), ("characters", "characters")];
const PART: Parameters = &[("string", "string"), ("start", "offset"), ("length", "length")];
const POSITION: Parameters = &[("haystack", "haystack"), ("needle", "needle"), ("offset", "offset")];
const REST: Parameters = &[("haystack", "haystack"), ("needle", "needle"), ("before_needle", "before_needle")];
const NEEDLE: Parameters = &[("haystack", "haystack"), ("needle", "needle")];

/// The functions of the mbstring extension with the single-byte function that gives the same result for ASCII text.
const REPLACEMENTS: &[(&str, &str, Parameters)] = &[
    ("mb_strlen", "strlen", TEXT),
    ("mb_strwidth", "strlen", TEXT),
    ("mb_substr", "substr", PART),
    ("mb_strcut", "substr", PART),
    ("mb_str_split", "str_split", &[("string", "string"), ("length", "length")]),
    (
        "mb_str_pad",
        "str_pad",
        &[("string", "string"), ("length", "length"), ("pad_string", "pad_string"), ("pad_type", "pad_type")],
    ),
    ("mb_strtolower", "strtolower", TEXT),
    ("mb_strtoupper", "strtoupper", TEXT),
    ("mb_lcfirst", "lcfirst", TEXT),
    ("mb_ucfirst", "ucfirst", TEXT),
    ("mb_trim", "trim", TRIMMED),
    ("mb_ltrim", "ltrim", TRIMMED),
    ("mb_rtrim", "rtrim", TRIMMED),
    ("mb_strpos", "strpos", POSITION),
    ("mb_stripos", "stripos", POSITION),
    ("mb_strrpos", "strrpos", POSITION),
    ("mb_strripos", "strripos", POSITION),
    ("mb_strstr", "strstr", REST),
    ("mb_stristr", "stristr", REST),
    ("mb_strrchr", "strrchr", REST),
    ("mb_substr_count", "substr_count", NEEDLE),
    ("mb_chr", "chr", &[("codepoint", "codepoint")]),
    ("mb_ord", "ord", &[("string", "character")]),
];

const CASE_FUNCTION: &str = "mb_convert_case";

/// The modes of `mb_convert_case()` that have a single-byte function.
const CASE_MODES: &[(&[u8], &str)] = &[
    (b"MB_CASE_LOWER", "strtolower"),
    (b"MB_CASE_LOWER_SIMPLE", "strtolower"),
    (b"MB_CASE_FOLD", "strtolower"),
    (b"MB_CASE_FOLD_SIMPLE", "strtolower"),
    (b"MB_CASE_UPPER", "strtoupper"),
    (b"MB_CASE_UPPER_SIMPLE", "strtoupper"),
];

#[derive(Debug, Clone, Copy)]
pub struct ReplaceMultibyteFunction;

impl Mutator for ReplaceMultibyteFunction {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "replace-multibyte-function",
            category: MutatorCategory::String,
            description: indoc! {"
                Replaces a function of the mbstring extension with the single-byte function, such as `mb_strlen()` with
                `strlen()`.

                Both functions give the same result for ASCII text. A test needs text with other characters, such as
                `\"é\"`, to see the difference.

                The new call has no encoding. The mutator leaves out a call with the encoding `8bit`, which already works
                on bytes, and a call on text that is known to be ASCII.
            "},
            original_example: indoc! {"
                <?php

                function get_initial(string $name): string
                {
                    return mb_substr($name, 0, 1, 'UTF-8');
                }
            "},
            mutated_example: indoc! {r"
                <?php

                function get_initial(string $name): string
                {
                    return \substr($name, 0, 1);
                }
            "},
            needs_facts: true,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::FunctionCall, NodeKind::FunctionPartialApplication]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let function = match node {
            Node::FunctionCall(call) => call.function,
            Node::FunctionPartialApplication(call) if call.argument_list.is_first_class_callable() => call.function,
            _ => return,
        };

        let replacement = REPLACEMENTS.iter().find(|(name, ..)| ctx.is_function_named(function, &[name]));
        match (node, replacement) {
            (Node::FunctionCall(call), _) if !depends_on_encoding(ctx, call) => {}
            (Node::FunctionCall(call), Some((_, name, parameters))) => {
                propose_function(ctx, call, name, get_common_parameters(ctx, call, parameters));
            }
            (Node::FunctionCall(call), None) if ctx.is_function_named(function, &[CASE_FUNCTION]) => {
                if let Some(name) = get_case_function(ctx, call) {
                    propose_function(ctx, call, name, TEXT);
                }
            }
            (_, Some((_, name, _))) => ctx.propose_operator(function.span(), &[b"\\", name.as_bytes()].concat()),
            _ => {}
        }
    }
}

/// Determines whether a call can give another result if it takes each byte as a character.
///
/// A call with unpacked arguments does not show which encoding it uses.
fn depends_on_encoding<'arena>(ctx: &MutationContext<'_, 'arena>, call: &FunctionCall<'arena>) -> bool {
    let arguments = &call.argument_list.arguments;
    if arguments
        .iter()
        .any(|argument| matches!(argument, Argument::Positional(argument) if argument.ellipsis.is_some()))
    {
        return false;
    }

    let is_binary = arguments.iter().skip(1).any(|argument| {
        matches!(
            unwrap_parenthesized(argument.value()),
            Expression::Literal(Literal::String(literal))
                if literal.value.is_some_and(|value| value.eq_ignore_ascii_case(b"8bit"))
        )
    });

    let text = get_argument(&call.argument_list, 0, "string")
        .or_else(|| get_argument(&call.argument_list, 0, "haystack"))
        .and_then(|text| get_known_text(ctx, text));
    let is_ascii = text.is_some_and(|text| text.iter().all(|byte| matches!(byte, b' '..=b'~')));

    !is_binary && (!is_ascii || ctx.is_function_named(call.function, &["mb_str_pad"]))
}

/// Returns the parameters that both functions have.
///
/// `strrchr()` has `$before_needle` since PHP 8.3. `trim()` does not accept `null` for the characters.
fn get_common_parameters<'arena>(
    ctx: &MutationContext<'_, 'arena>,
    call: &FunctionCall<'arena>,
    parameters: Parameters,
) -> Parameters {
    if parameters == REST
        && ctx.php_version < PHPVersion::PHP83
        && ctx.is_function_named(call.function, &["mb_strrchr"])
    {
        return NEEDLE;
    }

    if parameters == TRIMMED && get_argument(&call.argument_list, 1, "characters").is_some_and(is_null) {
        return TEXT;
    }

    parameters
}

/// Returns the function that does the same for ASCII text as `mb_convert_case()` with the mode of the call.
fn get_case_function<'arena>(ctx: &MutationContext<'_, 'arena>, call: &FunctionCall<'arena>) -> Option<&'static str> {
    let Expression::ConstantAccess(constant) = unwrap_parenthesized(get_argument(&call.argument_list, 1, "mode")?)
    else {
        return None;
    };

    let name = ctx.get_global_name(&constant.name);
    let name = name.strip_prefix(b"\\").unwrap_or(name);

    CASE_MODES.iter().find(|(mode, _)| *mode == name).map(|(_, function)| *function)
}

#[cfg(test)]
mod tests {
    use mago_php_version::PHPVersion;

    use crate::facts::Kind;
    use crate::tests::assert_mutants;
    use crate::tests::facts::facts;

    const CODE: &str = "replace-multibyte-function";

    #[test]
    fn each_function_becomes_the_single_byte_one_without_the_encoding() {
        for (call, expected) in [
            ("mb_strlen($a, $z)", "strlen($a)"),
            ("mb_strwidth($a, $z)", "strlen($a)"),
            ("mb_substr($a, $b, $c, $z)", "substr($a, $b, $c)"),
            ("mb_strcut($a, $b, $c, $z)", "substr($a, $b, $c)"),
            ("mb_str_split($a, $b, $z)", "str_split($a, $b)"),
            ("mb_str_pad($a, $b, $c, $d, $z)", "str_pad($a, $b, $c, $d)"),
            ("mb_strtolower($a, $z)", "strtolower($a)"),
            ("mb_strtoupper($a, $z)", "strtoupper($a)"),
            ("mb_lcfirst($a, $z)", "lcfirst($a)"),
            ("mb_ucfirst($a, $z)", "ucfirst($a)"),
            ("mb_trim($a, $b, $z)", "trim($a, $b)"),
            ("mb_ltrim($a, $b, $z)", "ltrim($a, $b)"),
            ("mb_rtrim($a, $b, $z)", "rtrim($a, $b)"),
            ("mb_strpos($a, $b, $c, $z)", "strpos($a, $b, $c)"),
            ("mb_stripos($a, $b, $c, $z)", "stripos($a, $b, $c)"),
            ("mb_strrpos($a, $b, $c, $z)", "strrpos($a, $b, $c)"),
            ("mb_strripos($a, $b, $c, $z)", "strripos($a, $b, $c)"),
            ("mb_strstr($a, $b, $c, $z)", "strstr($a, $b, $c)"),
            ("mb_stristr($a, $b, $c, $z)", "stristr($a, $b, $c)"),
            ("mb_strrchr($a, $b, $c, $z)", "strrchr($a, $b, $c)"),
            ("mb_substr_count($a, $b, $z)", "substr_count($a, $b)"),
            ("mb_chr($a, $z)", "chr($a)"),
            ("mb_ord($a, $z)", "ord($a)"),
        ] {
            assert_mutants(CODE, &format!("$x = {call};"), &[&format!("$x = \\{expected};")]);
        }
    }

    #[test]
    fn named_arguments_get_the_names_of_the_new_function() {
        assert_mutants(
            CODE,
            "$x = mb_substr($a, encoding: $z, length: 2, start: 1);",
            &["$x = \\substr($a, length: 2, offset: 1);"],
        );
        assert_mutants(CODE, "$x = mb_ord(string: $a);", &["$x = \\ord(character: $a);"]);
    }

    #[test]
    fn a_case_conversion_with_a_single_byte_function_changes() {
        for (mode, function) in [("LOWER", "strtolower"), ("FOLD", "strtolower"), ("UPPER_SIMPLE", "strtoupper")] {
            assert_mutants(
                CODE,
                &format!("namespace A; $x = mb_convert_case($a, MB_CASE_{mode}, $z);"),
                &[&format!("namespace A; $x = \\{function}($a);")],
            );
        }

        assert_mutants(CODE, "$x = mb_convert_case($a, MB_CASE_TITLE); $x = mb_convert_case($a, $b);", &[]);
    }

    #[test]
    fn a_reference_to_the_function_changes_too() {
        assert_mutants(CODE, "$x = array_map(mb_strlen(...), $a);", &["$x = array_map(\\strlen(...), $a);"]);
        assert_mutants(CODE, "$x = mb_strlen(?); $x = mb_convert_case(...);", &[]);
    }

    #[test]
    fn a_parameter_that_the_new_function_does_not_accept_goes_away() {
        let code = "$x = mb_strrchr($a, $b, true);";

        facts().with_php_version(PHPVersion::PHP82).assert_mutants(CODE, code, &["$x = \\strrchr($a, $b);"]);
        facts().with_php_version(PHPVersion::PHP83).assert_mutants(CODE, code, &["$x = \\strrchr($a, $b, true);"]);
        assert_mutants(CODE, "$x = mb_trim($a, null, $z);", &["$x = \\trim($a);"]);
    }

    #[test]
    fn a_call_that_works_on_bytes_has_no_mutant() {
        assert_mutants(CODE, "$x = mb_strlen($a, '8bit'); $x = mb_substr($a, 1, encoding: '8BIT');", &[]);
        assert_mutants(CODE, "$x = mb_strlen($a, 'UTF-8');", &["$x = \\strlen($a);"]);
        assert_mutants(CODE, "$x = mb_strlen(...$a);", &[]);
    }

    #[test]
    fn text_that_is_known_to_be_ascii_has_no_mutant() {
        assert_mutants(CODE, "$x = mb_strlen('abc');", &[]);
        assert_mutants(CODE, "$x = mb_strlen('é');", &["$x = \\strlen('é');"]);
        assert_mutants(CODE, "$x = mb_str_pad('a', 3, $b);", &["$x = \\str_pad('a', 3, $b);"]);
        facts().with_type("A", &[Kind::text(b"abc")]).assert_mutants(CODE, "$x = mb_strpos(A, $b);", &[]);
    }

    #[test]
    fn a_function_without_a_single_byte_equal_has_no_mutant() {
        assert_mutants(CODE, "mb_parse_str($a, $b); mb_send_mail($a, $b, $c); mb_check_encoding($a);", &[]);
        assert_mutants(CODE, "$a->mb_strlen($b);", &[]);
    }
}
