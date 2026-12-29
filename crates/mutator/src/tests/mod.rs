use std::borrow::Cow;

use mago_allocator::LocalArena;
use mago_database::file::File;
use mago_names::resolver::NameResolver;
use mago_php_version::PHPVersion;
use mago_syntax::parser::parse_file;
use mago_syntax::settings::ParserSettings;
use mago_text_edit::TextEditor;
use pretty_assertions::assert_eq;

use crate::facts::Facts;
use crate::facts::NoFacts;
use crate::generator::GenerationResult;
use crate::generator::generate_with_facts as generate_program;
use crate::mutator::AnyMutator;
use crate::registry::MutatorRegistry;

pub(super) mod facts;

pub(super) fn generate_with(registry: &MutatorRegistry, name: &'static str, code: &str) -> GenerationResult {
    generate_with_facts(registry, PHPVersion::LATEST, name, code, &NoFacts)
}

pub(super) fn generate_with_facts(
    registry: &MutatorRegistry,
    php_version: PHPVersion,
    name: &'static str,
    code: &str,
    facts: &dyn Facts,
) -> GenerationResult {
    let arena = LocalArena::new();
    let file = File::ephemeral(Cow::Borrowed(name.as_bytes()), Cow::Owned(code.as_bytes().to_vec()));

    let program = parse_file(&arena, &file);
    assert!(!program.has_errors(), "Failed to parse `{code}`: {:?}", program.errors);

    let resolved_names = NameResolver::new(&arena).resolve(program);

    generate_program(registry, php_version, ParserSettings::default(), &file, program, &resolved_names, facts)
}

pub(super) fn registry_of(names: &[&str]) -> MutatorRegistry {
    let registry = MutatorRegistry::build(&names.iter().copied().collect());
    assert_eq!(registry.len(), names.len(), "Unknown mutator in {names:?}");

    registry
}

pub(super) fn generate_only(mutator: &str, code: &str) -> GenerationResult {
    generate_with(&registry_of(&[mutator]), "test.php", code)
}

pub(super) fn apply(code: &str, result: &GenerationResult) -> Vec<String> {
    result
        .mutants
        .iter()
        .map(|mutant| {
            let mut editor = TextEditor::new(code.as_bytes());
            editor.apply_batch(mutant.edits.clone(), None::<fn(&[u8]) -> bool>);

            String::from_utf8_lossy(&editor.finish()).into_owned()
        })
        .collect()
}

/// Asserts the exact list of sources that a mutator makes from a list of statements.
pub(super) fn assert_mutants(mutator: &str, code: &str, expected: &[&str]) {
    let code = format!("<?php {code}");
    let expected: Vec<String> = expected.iter().map(|source| format!("<?php {source}")).collect();

    let result = generate_only(mutator, &code);

    assert_eq!(apply(&code, &result), expected);
    assert_eq!(result.dropped, 0);
    assert!(result.mutants.iter().all(|mutant| mutant.mutator == mutator));
}

/// Asserts the literals that a mutator makes from a literal with a pattern, in a call that uses the text of the match.
#[track_caller]
pub(super) fn assert_patterns(mutator: &str, pattern: &str, expected: &[&str]) {
    let code = format!("<?php preg_match_all({pattern}, $a, $b);");
    let result = generate_only(mutator, &code);
    let expected: Vec<_> = expected.iter().map(|pattern| format!("<?php preg_match_all({pattern}, $a, $b);")).collect();

    assert_eq!(apply(&code, &result), expected, "{pattern}");
    assert_eq!((result.dropped, result.dropped_by_semantics), (0, 0));
}

/// A mutator that makes no mutant of its example without the types of the analyzer must be one that needs facts.
#[test]
fn the_example_of_each_mutator_is_one_of_its_mutants() {
    for meta in AnyMutator::ALL.iter().map(AnyMutator::meta) {
        let mutants = apply(meta.original_example, &generate_only(meta.code, meta.original_example));
        let is_typed = meta.needs_facts && mutants.is_empty();

        assert!(is_typed || mutants.iter().any(|mutant| mutant == meta.mutated_example), "{}: {mutants:?}", meta.code);
    }
}
