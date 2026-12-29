use indoc::indoc;

use mago_span::HasSpan;
use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;
use crate::mutator::Mutator;
use crate::mutator::MutatorCategory;
use crate::mutator::MutatorMeta;

#[derive(Debug, Clone, Copy)]
pub struct RemoveYieldKey;

impl Mutator for RemoveYieldKey {
    fn meta() -> &'static MutatorMeta {
        const META: MutatorMeta = MutatorMeta {
            code: "remove-yield-key",
            category: MutatorCategory::Array,
            description: indoc! {"
                Removes the key from `yield $key => $value`.

                PHP then numbers the values from `0`. A test that reads only the values of the generator does not see
                the difference.
            "},
            original_example: indoc! {"
                <?php

                function get_prices(array $products): iterable
                {
                    foreach ($products as $product) {
                        yield $product->name => $product->price;
                    }
                }
            "},
            mutated_example: indoc! {"
                <?php

                function get_prices(array $products): iterable
                {
                    foreach ($products as $product) {
                        yield $product->price;
                    }
                }
            "},
            needs_facts: false,
        };

        &META
    }

    fn targets() -> &'static [NodeKind] {
        &[NodeKind::YieldPair]
    }

    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
        if let Node::YieldPair(pair) = node {
            ctx.propose_operator(pair.key.span().to_end(pair.value.span().start), b"");
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_mutants;

    const CODE: &str = "remove-yield-key";

    #[test]
    fn only_the_value_stays() {
        assert_mutants(CODE, "function f() { yield $a => $b; }", &["function f() { yield $b; }"]);
        assert_mutants(CODE, "function f() { yield($a)=>g(); }", &["function f() { yield g(); }"]);
        assert_mutants(CODE, "function f() { yield $a; yield from $b; }", &[]);
    }
}
