use mago_allocator::LocalArena;
use mago_database::file::File;
use mago_names::ResolvedNames;
use mago_php_version::PHPVersion;
use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::cst::Node;
use mago_syntax::cst::Program;
use mago_syntax::settings::ParserSettings;
use mago_text_edit::TextEdit;

use crate::context::MutationContext;
use crate::context::ProposedEdits;
use crate::facts::Facts;
use crate::facts::NoFacts;
use crate::ignore::IgnoreComments;
use crate::mutant::Mutant;
use crate::mutant::MutantId;
use crate::registry::MutatorRegistry;
use crate::symbol::enclosing_symbol;
use crate::validator::Rejection;
use crate::validator::Validator;

/// The outcome of generating the mutants of one file.
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct GenerationResult {
    /// The mutants, ordered by position, mutator name, and replacement.
    pub mutants: Vec<Mutant>,
    /// The number of proposals that were dropped, because they do not parse or do not change the source.
    pub dropped: usize,
    /// The number of proposals that were dropped, because they have a semantic error that the source does not have.
    pub dropped_by_semantics: usize,
    /// The mutants that are valid only if the parents of a class-like allow them, in the same order.
    pub unchecked: Vec<UncheckedMutant>,
    /// The number of valid mutants that the comments of the file exclude.
    pub ignored: usize,
}

/// A mutant that gives a method a narrower visibility than a parent of its class-like can require.
///
/// PHP does not load the class-like if a parent class, an interface, or a trait requires the original visibility. The source
/// file does not contain all of them, so [`GenerationResult::check_hierarchy`] decides about the mutant.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct UncheckedMutant {
    pub mutant: Mutant,
    /// Whether the comments of the file exclude the mutant.
    pub is_ignored: bool,
}

impl GenerationResult {
    /// Accepts the unchecked mutants that `is_allowed` allows, and drops the other ones.
    pub fn check_hierarchy(&mut self, mut is_allowed: impl FnMut(&Mutant) -> bool) {
        for UncheckedMutant { mutant, is_ignored } in std::mem::take(&mut self.unchecked) {
            if !is_allowed(&mutant) {
                continue;
            }

            if is_ignored {
                self.ignored += 1;
            } else {
                self.mutants.push(mutant);
            }
        }

        self.mutants.sort_by(|a, b| {
            let left = (a.span.start, a.mutator, &a.replacement, a.span.end);
            let right = (b.span.start, b.mutator, &b.replacement, b.span.end);

            left.cmp(&right)
        });
    }
}

#[derive(Debug)]
struct Proposal {
    mutator: &'static str,
    symbol: Option<String>,
    node: Span,
    edits: Vec<TextEdit>,
    needs_hierarchy: bool,
}

#[derive(Debug)]
struct Candidate {
    proposal: Proposal,
    span: Span,
    replacement: Vec<u8>,
}

/// Generates the mutants of a parsed file.
///
/// Attributes, `declare` directives, interfaces, and abstract methods are never mutated. The values of constants,
/// enum cases, and properties are mutated only when they are declared inside a function-like.
///
/// A comment with `@mago-ignore mutate` excludes the construct that follows it, or the mutants on its line if it is at the
/// end of a line of code.
///
/// A program with parse errors has no mutants.
#[must_use]
pub fn generate<'arena>(
    registry: &MutatorRegistry,
    php_version: PHPVersion,
    parser_settings: ParserSettings,
    source_file: &File,
    program: &Program<'arena>,
    resolved_names: &ResolvedNames<'arena>,
) -> GenerationResult {
    generate_with_facts(registry, php_version, parser_settings, source_file, program, resolved_names, &NoFacts)
}

/// Generates the mutants of a parsed file, as [`generate`] does, with the facts that a project knows about it.
#[must_use]
pub fn generate_with_facts<'arena>(
    registry: &MutatorRegistry,
    php_version: PHPVersion,
    parser_settings: ParserSettings,
    source_file: &File,
    program: &Program<'arena>,
    resolved_names: &ResolvedNames<'arena>,
    facts: &dyn Facts,
) -> GenerationResult {
    let mut result = GenerationResult::default();
    if program.has_errors() {
        return result;
    }

    let mut context = MutationContext::new(php_version, source_file, resolved_names, facts);
    let proposals = collect_proposals(Node::Program(program), registry, &mut context);

    let mut validator = Validator::new(php_version, parser_settings, source_file, program, resolved_names);
    let mut candidates = Vec::with_capacity(proposals.len());
    for proposal in proposals {
        match validator.validate(&proposal.edits) {
            Ok((span, replacement)) => candidates.push(Candidate { proposal, span, replacement }),
            Err(Rejection::Syntax) => result.dropped += 1,
            Err(Rejection::Semantics) => result.dropped_by_semantics += 1,
        }
    }

    candidates.sort_by(|a, b| {
        let left = (a.span.start, a.proposal.mutator, &a.replacement, a.span.end);
        let right = (b.span.start, b.proposal.mutator, &b.replacement, b.span.end);

        left.cmp(&right)
    });

    let arena = LocalArena::new();
    let comments = IgnoreComments::new(&arena, source_file, program);

    for Candidate { proposal, span, replacement } in candidates {
        let Proposal { mutator, symbol, node, edits, needs_hierarchy } = proposal;
        let mutant = Mutant {
            id: MutantId::new(&source_file.name, mutator, span, &replacement),
            mutator,
            file_id: source_file.id,
            span,
            edits,
            original: source_file.contents[span.to_range_usize()].to_vec(),
            replacement,
            symbol,
            line: source_file.line_number(span.start.offset) + 1,
        };
        let is_ignored = comments.exclude(mutant.mutator, node, mutant.line);

        if needs_hierarchy {
            result.unchecked.push(UncheckedMutant { mutant, is_ignored });
        } else if is_ignored {
            result.ignored += 1;
        } else {
            result.mutants.push(mutant);
        }
    }

    result
}

/// Collects the changes that the mutators propose.
fn collect_proposals<'ctx, 'arena>(
    root: Node<'ctx, 'arena>,
    registry: &MutatorRegistry,
    context: &mut MutationContext<'ctx, 'arena>,
) -> Vec<Proposal> {
    enum Op<'ctx, 'arena> {
        Enter(Node<'ctx, 'arena>),
        Exit,
    }

    let mut proposals = Vec::new();
    let mut stack = vec![Op::Enter(root)];

    while let Some(op) = stack.pop() {
        let node = match op {
            Op::Enter(node) => node,
            Op::Exit => {
                context.pop_ancestor();
                continue;
            }
        };

        if is_skipped(node, context.ancestors()) {
            continue;
        }

        for (mutator, uses_facts) in registry.for_kind(node.kind()) {
            if uses_facts {
                mutator.mutate(context, node);
            } else {
                let facts = std::mem::replace(&mut context.facts, &NoFacts);
                mutator.mutate(context, node);
                context.facts = facts;
            }

            for ProposedEdits { edits, needs_hierarchy } in context.take_proposals() {
                let symbol = enclosing_symbol(context.resolved_names, context.ancestors());

                proposals.push(Proposal {
                    mutator: mutator.meta().code,
                    symbol,
                    node: node.span(),
                    edits,
                    needs_hierarchy,
                });
            }
        }

        context.push_ancestor(node);
        stack.push(Op::Exit);

        let start = stack.len();
        node.visit_children(|child| stack.push(Op::Enter(child)));
        stack[start..].reverse();
    }

    proposals
}

fn is_skipped(node: Node<'_, '_>, ancestors: &[Node<'_, '_>]) -> bool {
    match node {
        Node::AttributeList(_) | Node::DeclareItem(_) => true,
        Node::Method(method) => method.is_abstract(),
        Node::ConstantItem(_)
        | Node::ClassLikeConstantItem(_)
        | Node::EnumCaseBackedItem(_)
        | Node::PropertyConcreteItem(_) => !ancestors.iter().any(is_function_like),
        _ => false,
    }
}

pub(crate) fn is_function_like(node: &Node<'_, '_>) -> bool {
    matches!(
        node,
        Node::Function(_) | Node::Method(_) | Node::PropertyHook(_) | Node::Closure(_) | Node::ArrowFunction(_)
    )
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use indoc::indoc;
    use pretty_assertions::assert_eq;

    use crate::generator::GenerationResult;
    use crate::mutant::Mutant;
    use crate::registry::MutatorRegistry;
    use crate::tests::assert_mutants;
    use crate::tests::generate_only;
    use crate::tests::generate_with;
    use crate::tests::registry_of;

    const SAMPLE: &str = indoc! {"
        <?php

        namespace App;

        function first(int $a, int $b): bool {
            return $a + $b > 10 && $a + $b == 12;
        }

        final class Second {
            public function third(int $a): int {
                $a += 1;

                return $a + 1 + 1;
            }
        }

        first(1 + 2, 3);
    "};

    fn generate_all(code: &str) -> Vec<Mutant> {
        let result = generate_with(&MutatorRegistry::default(), "src/sample.php", code);
        assert_eq!(result.dropped, 0);

        result.mutants
    }

    fn symbols(code: &str) -> Vec<Option<String>> {
        generate_only("swap-arithmetic-operator", code).mutants.into_iter().map(|mutant| mutant.symbol).collect()
    }

    #[test]
    fn every_kind_of_executable_code_is_mutated() {
        assert_mutants("swap-arithmetic-operator", "$a + 1;", &["$a - 1;"]);
        assert_mutants(
            "swap-arithmetic-operator",
            "function f($a) { return $a + 1; }",
            &["function f($a) { return $a - 1; }"],
        );
        assert_mutants(
            "swap-arithmetic-operator",
            "class A { function f($a) { return $a + 1; } }",
            &["class A { function f($a) { return $a - 1; } }"],
        );
        assert_mutants(
            "swap-arithmetic-operator",
            "trait A { function f($a) { return $a + 1; } }",
            &["trait A { function f($a) { return $a - 1; } }"],
        );
        assert_mutants(
            "swap-arithmetic-operator",
            "enum A { function f($a) { return $a + 1; } }",
            &["enum A { function f($a) { return $a - 1; } }"],
        );
        assert_mutants(
            "swap-arithmetic-operator",
            "f(function ($a) { return $a + 1; });",
            &["f(function ($a) { return $a - 1; });"],
        );
        assert_mutants("swap-arithmetic-operator", "f(fn($a) => $a + 1);", &["f(fn($a) => $a - 1);"]);
        assert_mutants(
            "swap-arithmetic-operator",
            "class A { public int $b { get => $this->c + 1; } }",
            &["class A { public int $b { get => $this->c - 1; } }"],
        );
        assert_mutants("swap-arithmetic-operator", r#""{$a[$b + 1]}";"#, &[r#""{$a[$b - 1]}";"#]);
    }

    #[test]
    fn parameter_defaults_and_static_variables_are_mutated() {
        assert_mutants("swap-arithmetic-operator", "function f($a = 1 + 2) {}", &["function f($a = 1 - 2) {}"]);
        assert_mutants(
            "swap-arithmetic-operator",
            "class A { function __construct(public int $a = 1 + 2) {} }",
            &["class A { function __construct(public int $a = 1 - 2) {} }"],
        );
        assert_mutants(
            "swap-arithmetic-operator",
            "function f() { static $a = 1 + 2; }",
            &["function f() { static $a = 1 - 2; }"],
        );
    }

    #[test]
    fn constants_and_property_defaults_are_not_mutated() {
        assert_mutants("swap-arithmetic-operator", "const A = 1 + 2;", &[]);
        assert_mutants("swap-arithmetic-operator", "class A { const B = 1 + 2; }", &[]);
        assert_mutants("swap-arithmetic-operator", "class A { public $b = 1 + 2; }", &[]);
        assert_mutants("swap-arithmetic-operator", "class A { public $b = 1 + 2 { get => 1; } }", &[]);
        assert_mutants("swap-arithmetic-operator", "enum A: int { case B = 1 + 2; }", &[]);
        assert_mutants("swap-arithmetic-operator", "new class { public $b = 1 + 2; };", &[]);
    }

    #[test]
    fn constants_and_property_defaults_inside_a_function_are_mutated() {
        assert_mutants(
            "swap-arithmetic-operator",
            "function f() { new class { const B = 1 + 2; public $c = 3 + 4; }; }",
            &[
                "function f() { new class { const B = 1 - 2; public $c = 3 + 4; }; }",
                "function f() { new class { const B = 1 + 2; public $c = 3 - 4; }; }",
            ],
        );
    }

    #[test]
    fn attributes_are_not_mutated() {
        assert_mutants("swap-arithmetic-operator", "#[A(1 + 2)] function f(#[B(1 + 2)] $a) {}", &[]);
        assert_mutants("swap-arithmetic-operator", "#[A(1 + 2)] class C { #[B(1 + 2)] function f() {} }", &[]);
        assert_mutants("swap-arithmetic-operator", "f(#[A(1 + 2)] fn() => 1);", &[]);
    }

    #[test]
    fn declare_directives_are_not_mutated() {
        assert_mutants(
            "swap-arithmetic-operator",
            "declare(ticks=1 + 2) { $a + 1; }",
            &["declare(ticks=1 + 2) { $a - 1; }"],
        );
    }

    #[test]
    fn comments_are_not_mutated() {
        assert_mutants("swap-arithmetic-operator", "/** $a + 1 */ function f() {} // $a + 1", &[]);
    }

    #[test]
    fn a_method_without_a_body_is_not_mutated() {
        assert_mutants("swap-arithmetic-operator", "interface A { const B = 1 + 2; function f($a = 1 + 2); }", &[]);
        assert_mutants("swap-arithmetic-operator", "abstract class A { abstract function f($a = 1 + 2); }", &[]);
    }

    #[test]
    fn symbols_name_the_enclosing_function_like() {
        assert_eq!(symbols("<?php 1 + 2;"), [None]);
        assert_eq!(symbols("<?php fn() => 1 + 2;"), [Some("{closure}".to_string())]);

        let code = indoc! {"
            <?php

            namespace App;

            function f($a = 1 + 2) {
                return fn() => function () { return 1 + 2; };
            }

            class C {
                public int $p { get => 1 + 2; set { f(1 + 2); } }

                function __construct(public int $q { get => 1 + 2; }) {}

                function m() {
                    return new class(1 + 2) { function n() { return 1 + 2; } };
                }
            }

            trait T { function m() { return 1 + 2; } }

            enum E { function m() { return 1 + 2; } }
        "};

        assert_eq!(
            symbols(code).into_iter().map(Option::unwrap_or_default).collect::<Vec<_>>(),
            [
                "App\\f",
                "App\\f::{closure}::{closure}",
                "App\\C::$p::get",
                "App\\C::$p::set",
                "App\\C::$q::get",
                "App\\C::m",
                "class@anonymous::n",
                "App\\T::m",
                "App\\E::m",
            ]
        );
    }

    #[test]
    fn a_mutant_describes_its_change() {
        let mutants = generate_only("swap-bitwise-operator", "<?php\n\n$a = $b ^ $c & $d;\n").mutants;
        let [_, mutant] = mutants.as_slice() else {
            panic!("Expected two mutants, found {mutants:?}");
        };

        assert_eq!(mutant.mutator, "swap-bitwise-operator");
        assert_eq!(mutant.span.to_offset_tuple(), (17, 24));
        assert_eq!(mutant.original, b"$c & $d");
        assert_eq!(mutant.replacement, b"($c | $d)");
        assert_eq!(mutant.symbol, None);
        assert_eq!(mutant.line, 3);
    }

    #[test]
    fn ids_are_the_same_in_every_release() {
        let ids: Vec<String> = generate_only("swap-arithmetic-operator", SAMPLE)
            .mutants
            .iter()
            .map(|mutant| mutant.id.to_string())
            .collect();

        assert_eq!(
            ids,
            [
                "593b2853b6436728",
                "423048fc6c0b1e9d",
                "760a623216713697",
                "f536d718048419ca",
                "2f371ad899b6b99f",
                "4937dc66982a8401",
            ]
        );
    }

    #[test]
    fn ids_are_unique_in_a_file() {
        let mutants = generate_all(SAMPLE);
        let ids: HashSet<_> = mutants.iter().map(|mutant| mutant.id).collect();

        assert!(mutants.len() > 5);
        assert_eq!(ids.len(), mutants.len());
    }

    #[test]
    fn equal_nodes_in_a_function_have_different_ids() {
        let mutants =
            generate_only("swap-arithmetic-operator", "<?php function f($a) { g($a + 1); g($a + 1); }").mutants;

        assert_eq!(mutants.len(), 2);
        assert_ne!(mutants[0].id, mutants[1].id);
    }

    #[test]
    fn ids_depend_on_the_file_name() {
        let registry = MutatorRegistry::default();
        let first = generate_with(&registry, "src/a.php", SAMPLE).mutants;
        let second = generate_with(&registry, "src/b.php", SAMPLE).mutants;

        assert_eq!(first.len(), second.len());
        assert!(first.iter().zip(&second).all(|(a, b)| a.id != b.id));
    }

    #[test]
    fn mutants_are_ordered_by_position_and_then_by_mutator() {
        let mutants = generate_all(SAMPLE);
        let keys: Vec<_> =
            mutants.iter().map(|mutant| (mutant.span.start, mutant.mutator, mutant.replacement.clone())).collect();

        assert!(keys.is_sorted());
        assert_eq!(mutants, generate_all(SAMPLE));

        let names: Vec<_> = generate_all("<?php $a == 1;").into_iter().map(|mutant| mutant.mutator).collect();
        assert_eq!(
            names,
            ["negate-comparison", "replace-equality-with-assignment", "decrement-number", "increment-number"]
        );
    }

    #[test]
    fn mutants_are_the_same_on_every_thread() {
        let registry = MutatorRegistry::default();
        let expected = generate_all(SAMPLE);

        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| assert_eq!(generate_with(&registry, "src/sample.php", SAMPLE).mutants, expected));
            }
        });
    }

    #[test]
    fn a_mutant_describes_a_removed_body() {
        let mutants = generate_only("remove-finally", "<?php try {} catch (A) {} finally { f(); }").mutants;

        assert_eq!(mutants.len(), 1);
        assert_eq!(mutants[0].original, b" finally { f(); }");
        assert_eq!(mutants[0].replacement, b"");
    }

    #[test]
    fn visibility_that_a_parent_can_require_needs_a_check() {
        let code = "<?php
        class A extends B {
            public function f() { return 1 + 2; }

            /** @mago-ignore mutate */
            public function g() {}

            protected function h() {}
        }";
        let registry = registry_of(&["reduce-visibility", "swap-arithmetic-operator"]);
        let mut result = generate_with(&registry, "test.php", code);
        let lines = |result: &GenerationResult| -> Vec<(&str, u32)> {
            result.mutants.iter().map(|mutant| (mutant.mutator, mutant.line)).collect()
        };
        assert_eq!(lines(&result), [("swap-arithmetic-operator", 3)]);
        assert_eq!((result.unchecked.len(), result.ignored), (3, 0));

        let mut without_parents = result.clone();
        without_parents.check_hierarchy(|_| false);
        assert_eq!(lines(&without_parents), [("swap-arithmetic-operator", 3)]);
        assert_eq!((without_parents.unchecked.len(), without_parents.ignored), (0, 0));

        result.check_hierarchy(|_| true);
        assert_eq!(
            lines(&result),
            [("reduce-visibility", 3), ("swap-arithmetic-operator", 3), ("reduce-visibility", 8)]
        );
        assert_eq!((result.unchecked.len(), result.ignored), (0, 1));
    }
}
