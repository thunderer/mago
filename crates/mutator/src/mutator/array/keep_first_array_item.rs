use indoc::indoc;

use mago_php_version::PHPVersion;
use mago_span::HasSpan;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Hint;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::generator::is_function_like;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;
use crate::mutator::array::is_array;
use crate::mutator::array::is_array_literal;
use crate::mutator::array::is_empty_array;
use crate::mutator::r#return::returns_reference;
use crate::mutator::utils::get_return_hint;

#[derive(Debug, Clone, Copy)]
pub struct KeepFirstArrayItem;

impl Mutator for KeepFirstArrayItem {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "keep-first-array-item",
            category: MutatorCategory::Array,
            description: indoc! {"
                Keeps only the first item, with its key, of a returned array or of a spread value such as `...$items`.

                A test that uses an array with one item does not see the difference.

                A returned value is an array if the function declares the return type `array`, or if the analyzer knows
                that the value is always an array. The mutator leaves out an array that is written in place, because
                `remove-array-item` changes its items. It also leaves out an array that is always empty.
            "},
            original_example: indoc! {"
                <?php

                function get_names(array $users): array
                {
                    return array_column($users, 'name');
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_names(array $users): array
                {
                    return \\array_slice(array_column($users, 'name'), 0, 1, true);
                }
            "},
            needs_facts: true,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::Return, NodeKind::VariadicArrayElement]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        let value = match node {
            Node::Return(r#return) => match r#return.value {
                Some(value)
                    if is_returned_array(ctx, value)
                        && !ctx.parents().find(is_function_like).is_some_and(returns_reference) =>
                {
                    value
                }
                _ => return,
            },
            Node::VariadicArrayElement(element) if !is_in_constant_expression(ctx) => element.value,
            _ => return,
        };

        if is_array_literal(value) || is_empty_array(ctx, value) {
            return;
        }

        let text = ctx.get_text(value.span());
        let array = if matches!(node, Node::Return(_)) || is_array(ctx, value) {
            text.to_vec()
        } else {
            [b"[...".as_slice(), text, b"]"].concat()
        };

        ctx.propose_operator(value.span(), &[b"\\array_slice(".as_slice(), &array, b", 0, 1, true)"].concat());
    }
}

fn is_returned_array(ctx: &MutationContext<'_, '_>, value: &Expression<'_>) -> bool {
    matches!(get_return_hint(ctx), Some(Hint::Array(_))) || is_array(ctx, value)
}

/// Determines whether the current node is in an expression where PHP does not allow a call.
fn is_in_constant_expression(ctx: &MutationContext<'_, '_>) -> bool {
    ctx.parents().take_while(|node| !is_function_like(node)).any(|node| match node {
        Node::ClassLikeConstantItem(_)
        | Node::ConstantItem(_)
        | Node::EnumCaseBackedItem(_)
        | Node::FunctionLikeParameterDefaultValue(_)
        | Node::PropertyConcreteItem(_) => true,
        Node::StaticConcreteItem(_) => ctx.php_version < PHPVersion::PHP83,
        _ => false,
    })
}

#[cfg(test)]
mod tests {
    use mago_php_version::PHPVersion;

    use crate::facts::Kind;
    use crate::tests::assert_mutants;
    use crate::tests::facts::facts;

    const CODE: &str = "keep-first-array-item";

    #[test]
    fn the_declared_return_type_makes_the_value_an_array() {
        assert_mutants(
            CODE,
            "function f(): array { return $a ?: g(); }",
            &["function f(): array { return \\array_slice($a ?: g(), 0, 1, true); }"],
        );
        assert_mutants(CODE, "function f(): ?array { return $a; }", &[]);
        assert_mutants(CODE, "function f(): iterable { return $a; }", &[]);
        assert_mutants(
            CODE,
            "function f(): array { return function () { return $a; }; }",
            &["function f(): array { return \\array_slice(function () { return $a; }, 0, 1, true); }"],
        );
    }

    #[test]
    fn the_known_type_makes_the_value_an_array() {
        let code = "function f() { return $a; }";

        facts().with_type("$a", &[Kind::ANY_ARRAY]).assert_mutants(
            CODE,
            code,
            &["function f() { return \\array_slice($a, 0, 1, true); }"],
        );
        facts().with_type("$a", &[Kind::ANY_ARRAY, Kind::Null]).assert_mutants(CODE, code, &[]);
        facts().assert_mutants(CODE, code, &[]);
    }

    #[test]
    fn a_spread_value_that_can_be_an_iterator_becomes_an_array_first() {
        facts().with_type("$a", &[Kind::ANY_ARRAY]).assert_mutants(
            CODE,
            "f([...$a, ...$b]);",
            &["f([...\\array_slice($a, 0, 1, true), ...$b]);", "f([...$a, ...\\array_slice([...$b], 0, 1, true)]);"],
        );
    }

    #[test]
    fn a_written_or_an_empty_array_is_ignored() {
        assert_mutants(CODE, "function f(): array { return ([$a, $b]); }", &[]);
        assert_mutants(CODE, "f([...[$a, $b]]);", &[]);
        facts().with_type("$a", &[Kind::EMPTY_ARRAY]).assert_mutants(
            CODE,
            "function f(): array { [...$a]; return $a; }",
            &[],
        );
    }

    #[test]
    fn a_returned_reference_is_ignored() {
        assert_mutants(CODE, "function &f(): array { return $a; }", &[]);
    }

    #[test]
    fn an_expression_that_allows_no_call_is_ignored() {
        assert_mutants(CODE, "function f($a = [...B]) {}", &[]);
        assert_mutants(CODE, "new class { const A = [...B]; public $c = [...B]; };", &[]);

        let code = "function f() { static $a = [...B]; }";
        facts().with_php_version(PHPVersion::PHP82).assert_mutants(CODE, code, &[]);
        facts().with_php_version(PHPVersion::PHP83).assert_mutants(
            CODE,
            code,
            &["function f() { static $a = [...\\array_slice([...B], 0, 1, true)]; }"],
        );
    }
}
