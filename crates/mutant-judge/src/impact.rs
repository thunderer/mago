use std::collections::BTreeSet;
use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::Arc;

use mago_codex::diff::CodebaseDiff;
use mago_codex::metadata::CodebaseMetadata;
use mago_codex::metadata::class_like::ClassLikeMetadata;
use mago_codex::metadata::flags::MetadataFlags;
use mago_codex::metadata::function_like::FunctionLikeMetadata;
use mago_codex::metadata::ttype::TypeMetadata;
use mago_codex::ttype::TType;
use mago_codex::ttype::TypeRef;
use mago_codex::ttype::union::TUnion;
use mago_database::file::File;
use mago_word::Word;
use mago_word::WordSet;
use mago_word::empty_word;

/// Methods that PHP calls without their name in the code, apart from the ones that start with `__`.
const IMPLICIT_METHODS: &[&[u8]] = &[
    b"current",
    b"getiterator",
    b"key",
    b"next",
    b"offsetexists",
    b"offsetget",
    b"offsetset",
    b"offsetunset",
    b"rewind",
    b"valid",
];

/// The files whose analysis a mutant can change.
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Impact {
    /// Only the mutated file: the declarations that other files see are the same.
    File,
    /// The mutated file, and the files that name one of the symbols or declare a descendant of one of the classes.
    Symbols(ChangedSymbols),
    /// Every file.
    Project,
}

#[derive(Debug, Default, Eq, PartialEq)]
pub(crate) struct ChangedSymbols {
    /// The lowercase names of functions and members, without the namespace, the class, and `$`.
    pub names: BTreeSet<Vec<u8>>,
    pub class_likes: WordSet,
}

/// The other names of the methods of traits, as pairs of a method and an alias, in lowercase.
#[derive(Debug)]
pub(crate) struct TraitAliases(BTreeSet<(Vec<u8>, Vec<u8>)>);

/// The identifiers that each file contains, in lowercase, with the ones that its expressions give as a text.
#[derive(Debug)]
pub(crate) struct IdentifierIndex(HashMap<Box<[u8]>, Vec<usize>>);

impl Impact {
    /// Compares the declarations of a file before and after a mutation.
    ///
    /// A scan also collects facts from the bodies, such as the assertions that a `return` implies, so a change inside a
    /// body can be visible to other files even though every signature is the same. `codebase` is the populated project
    /// before the mutation, because a function can be pure there and not in its own file.
    pub fn between(original: &CodebaseMetadata, mutated: &CodebaseMetadata, codebase: &CodebaseMetadata) -> Self {
        let mut symbols = ChangedSymbols::default();
        let is_local = symbols.add_signatures(original, mutated)
            && symbols.add_functions(original, mutated, codebase)
            && symbols.add_class_likes(original, mutated)
            && has_same_constants(original, mutated)
            && get_aliases(original) == get_aliases(mutated)
            && get_anonymous_parents(original) == get_anonymous_parents(mutated);

        if !is_local {
            Self::Project
        } else if symbols.names.is_empty() && symbols.class_likes.is_empty() {
            Self::File
        } else {
            Self::Symbols(symbols)
        }
    }
}

impl ChangedSymbols {
    fn add_signatures(&mut self, original: &CodebaseMetadata, mutated: &CodebaseMetadata) -> bool {
        get_changed_functions(original, mutated)
            .is_some_and(|functions| functions.into_iter().all(|(scope, name)| self.add_function(scope, name)))
    }

    fn add_functions(
        &mut self,
        original: &CodebaseMetadata,
        mutated: &CodebaseMetadata,
        codebase: &CodebaseMetadata,
    ) -> bool {
        count_functions(original) == count_functions(mutated)
            && original.function_likes.iter().all(|(&(scope, name), metadata)| {
                if is_synthetic(scope) || is_synthetic(name) {
                    return true;
                }

                let Some(mutated) = mutated.function_likes.get(&(scope, name)) else {
                    return false;
                };

                if metadata.flags.calls_parent_constructor() != mutated.flags.calls_parent_constructor()
                    && !scope.is_empty()
                {
                    self.class_likes.insert(scope);
                }

                let populated = codebase.function_likes.get(&(scope, name));
                let is_pure = [Some(metadata), Some(mutated), populated]
                    .into_iter()
                    .flatten()
                    .any(|metadata| can_be_pure(metadata.flags));

                has_same_body_facts(metadata, mutated, is_pure)
                    || (!original.class_likes.get(&scope).is_some_and(|class_like| class_like.kind.is_trait())
                        && has_same_body_facts(metadata, mutated, false)
                        && self.add_named_function(scope, name))
                    || self.add_function(scope, name)
            })
    }

    fn add_class_likes(&mut self, original: &CodebaseMetadata, mutated: &CodebaseMetadata) -> bool {
        let count =
            |codebase: &CodebaseMetadata| codebase.class_likes.keys().filter(|&&name| !is_synthetic(name)).count();

        count(original) == count(mutated)
            && original.class_likes.iter().all(|(&name, metadata)| {
                is_synthetic(name)
                    || mutated
                        .class_likes
                        .get(&name)
                        .is_some_and(|mutated| self.add_class_like(name, metadata, mutated))
            })
    }

    fn add_class_like(&mut self, name: Word, original: &ClassLikeMetadata, mutated: &ClassLikeMetadata) -> bool {
        for (original, mutated) in [
            (&original.methods_called_on_this, &mutated.methods_called_on_this),
            (&original.properties_accessed_on_this, &mutated.properties_accessed_on_this),
        ] {
            self.names.extend(original.symmetric_difference(mutated).map(|name| to_identifier(*name)));
        }

        if original.constructor_assigned_inherited_properties != mutated.constructor_assigned_inherited_properties
            || original.initialized_properties != mutated.initialized_properties
        {
            self.class_likes.insert(name);
        }

        original.flags == mutated.flags
    }

    /// Adds a function. PHP can call some methods without their name in the code.
    fn add_function(&mut self, scope: Word, name: Word) -> bool {
        (scope.is_empty() || !is_implicit_method(name.as_bytes())) && self.add_named_function(scope, name)
    }

    /// Adds a function for a fact that the analyzer reads only where the code names the function.
    ///
    /// The method of a trait can have another name in the code that calls it.
    fn add_named_function(&mut self, scope: Word, name: Word) -> bool {
        if !scope.is_empty() {
            if name.as_bytes().starts_with(b"__") {
                return false;
            }

            self.class_likes.insert(scope);
        }

        self.names.insert(to_identifier(name));

        true
    }
}

impl TraitAliases {
    pub fn new(codebase: &CodebaseMetadata) -> Self {
        let aliases = codebase.class_likes.values().flat_map(|metadata| metadata.get_trait_alias_map());

        Self(aliases.map(|(alias, method)| (to_identifier(*method), to_identifier(*alias))).collect())
    }

    /// Adds the aliases of the names, and the aliases of these.
    ///
    /// Returns `false` if PHP can call one of them without its name in the code.
    pub fn extend(&self, names: &mut BTreeSet<Vec<u8>>) -> bool {
        let mut queue: Vec<_> = names.iter().cloned().collect();
        while let Some(name) = queue.pop() {
            for (_, alias) in self.0.range((name.clone(), Vec::new())..).take_while(|(method, _)| *method == name) {
                if is_implicit_method(alias) {
                    return false;
                }

                if names.insert(alias.clone()) {
                    queue.push(alias.clone());
                }
            }
        }

        true
    }
}

impl IdentifierIndex {
    /// `texts` has the names that the expressions of each file give as a text, in the order of the files.
    pub fn new(files: &[Arc<File>], texts: &[HashSet<Box<[u8]>>]) -> Self {
        let mut index: HashMap<Box<[u8]>, Vec<usize>> = HashMap::new();
        for (position, (file, texts)) in files.iter().zip(texts).enumerate() {
            let contents = file.contents.to_ascii_lowercase();
            let identifiers = contents.split(|byte| !is_identifier_byte(*byte)).filter(|part| !part.is_empty());
            for identifier in identifiers.chain(texts.iter().map(AsRef::as_ref)) {
                if let Some(positions) = index.get_mut(identifier) {
                    if positions.last() != Some(&position) {
                        positions.push(position);
                    }
                } else {
                    index.insert(identifier.into(), vec![position]);
                }
            }
        }

        Self(index)
    }

    /// Returns the positions of the files that contain the identifier.
    pub fn get(&self, identifier: &[u8]) -> &[usize] {
        self.0.get(identifier).map_or(&[], Vec::as_slice)
    }
}

/// Whether a mutant keeps every declaration that the population of an unrelated class can read: the names, the
/// ancestors, the constants, the properties, and the types of the functions.
pub(crate) fn has_same_types(original: &CodebaseMetadata, mutated: &CodebaseMetadata) -> bool {
    get_changed_functions(original, mutated).is_some()
        && count_functions(original) == count_functions(mutated)
        && original.function_likes.iter().all(|(&(scope, name), metadata)| {
            is_synthetic(scope)
                || is_synthetic(name)
                || mutated
                    .function_likes
                    .get(&(scope, name))
                    .is_some_and(|mutated| has_same_function_types(metadata, mutated))
        })
        && original.class_likes.len() == mutated.class_likes.len()
        && original.class_likes.iter().all(|(&name, metadata)| {
            is_synthetic(name)
                || mutated.class_likes.get(&name).is_some_and(|mutated| {
                    metadata.kind == mutated.kind
                        && metadata.flags == mutated.flags
                        && metadata.direct_parent_class == mutated.direct_parent_class
                        && metadata.direct_parent_interfaces == mutated.direct_parent_interfaces
                        && metadata.used_traits == mutated.used_traits
                })
        })
        && has_same_constants(original, mutated)
        && get_aliases(original) == get_aliases(mutated)
        && get_anonymous_parents(original) == get_anonymous_parents(mutated)
}

/// Returns the functions and the methods with a different signature, or `None` if another declaration differs.
fn get_changed_functions(original: &CodebaseMetadata, mutated: &CodebaseMetadata) -> Option<Vec<(Word, Word)>> {
    let diff = CodebaseDiff::between(original, mutated);
    let changed = diff.get_changed();
    let mut functions = Vec::new();
    for &(name, member) in changed {
        if original.function_likes.contains_key(&(name, member)) {
            functions.push((name, member));
        } else if member.is_empty() && original.function_likes.contains_key(&(empty_word(), name)) {
            functions.push((empty_word(), name));
        } else if !member.is_empty()
            || !changed.iter().any(|&(class_like, member)| class_like == name && !member.is_empty())
        {
            return None;
        }
    }

    Some(functions)
}

fn count_functions(codebase: &CodebaseMetadata) -> usize {
    codebase.function_likes.keys().filter(|&&(scope, name)| !is_synthetic(scope) && !is_synthetic(name)).count()
}

fn has_same_function_types(original: &FunctionLikeMetadata, mutated: &FunctionLikeMetadata) -> bool {
    let has_same_union = |original: &Option<TypeMetadata>, mutated: &Option<TypeMetadata>| {
        original.as_ref().map(|metadata| &metadata.type_union) == mutated.as_ref().map(|metadata| &metadata.type_union)
    };

    original.flags.is_pure() == mutated.flags.is_pure()
        && original.template_types == mutated.template_types
        && has_same_union(&original.return_type_metadata, &mutated.return_type_metadata)
        && has_same_union(&original.return_type_declaration_metadata, &mutated.return_type_declaration_metadata)
        && original.parameters.len() == mutated.parameters.len()
        && original.parameters.iter().zip(&mutated.parameters).all(|(original, mutated)| {
            original.name == mutated.name
                && original.flags == mutated.flags
                && has_same_union(&original.type_metadata, &mutated.type_metadata)
                && has_same_union(&original.type_declaration_metadata, &mutated.type_declaration_metadata)
                && has_same_union(&original.out_type, &mutated.out_type)
                && has_same_union(&original.closure_this_type, &mutated.closure_this_type)
        })
}

/// Compares the facts from a body that other files can read.
///
/// The analyzer reads `HAS_THROW` of a function only after it knows that the function is pure, and it reads
/// `CALLS_PARENT_CONSTRUCTOR` only of the ancestors of a class that it analyzes.
fn has_same_body_facts(original: &FunctionLikeMetadata, mutated: &FunctionLikeMetadata, is_pure: bool) -> bool {
    let mut hidden = MetadataFlags::CALLS_PARENT_CONSTRUCTOR;
    if !is_pure {
        hidden |= MetadataFlags::HAS_THROW;
    }

    original.flags | hidden == mutated.flags | hidden
        && original.assertions == mutated.assertions
        && original.if_true_assertions == mutated.if_true_assertions
        && original.if_false_assertions == mutated.if_false_assertions
        && original.assertions_inferred == mutated.assertions_inferred
        && original.globals_accessed == mutated.globals_accessed
        && original.thrown_types.len() == mutated.thrown_types.len()
}

fn can_be_pure(flags: MetadataFlags) -> bool {
    flags.is_pure() || flags.is_mutation_free() || flags.is_external_mutation_free()
}

fn has_same_constants(original: &CodebaseMetadata, mutated: &CodebaseMetadata) -> bool {
    original.constants.len() == mutated.constants.len()
        && original.constants.iter().all(|(name, constant)| {
            mutated.constants.get(name).is_some_and(|mutated| {
                constant.inferred_type == mutated.inferred_type && constant.flags == mutated.flags
            })
        })
}

fn get_aliases(codebase: &CodebaseMetadata) -> BTreeSet<(Word, Word)> {
    codebase.class_like_alias_declarations().map(|(alias, target, _)| (alias, target)).collect()
}

fn get_anonymous_parents(codebase: &CodebaseMetadata) -> Vec<BTreeSet<Word>> {
    let mut parents: Vec<BTreeSet<Word>> = codebase
        .class_likes
        .iter()
        .filter(|&(&name, _)| is_synthetic(name))
        .map(|(_, metadata)| {
            metadata
                .direct_parent_interfaces
                .iter()
                .chain(&metadata.used_traits)
                .copied()
                .chain(metadata.direct_parent_class)
                .collect()
        })
        .collect();

    parents.sort_unstable();
    parents
}

/// Closures and anonymous classes get a name with their position, and no other file can name them.
pub(crate) fn is_synthetic(name: Word) -> bool {
    name.as_bytes().starts_with(b"{")
}

/// Whether PHP can call a method without its name in the code.
fn is_implicit_method(name: &[u8]) -> bool {
    name.starts_with(b"__") || IMPLICIT_METHODS.contains(&name)
}

/// Returns the names of functions and members that the values of the expressions of a file can hold, in lowercase.
pub(crate) fn collect_names<'types>(types: impl IntoIterator<Item = &'types TUnion>) -> HashSet<Box<[u8]>> {
    let mut names = HashSet::new();
    let mut nodes = Vec::new();
    for r#type in types {
        r#type.append_child_nodes(&mut nodes);
        while let Some(node) = nodes.pop() {
            let atomic = match node {
                TypeRef::Union(union) => {
                    union.append_child_nodes(&mut nodes);

                    continue;
                }
                TypeRef::Atomic(atomic) => atomic,
            };

            atomic.append_child_nodes(&mut nodes);
            if let Some(value) = atomic.get_literal_string_value()
                && value.iter().all(|byte| is_identifier_byte(*byte) || matches!(byte, b'\\' | b':'))
            {
                let start =
                    value.iter().rposition(|byte| !is_identifier_byte(*byte)).map_or(0, |position| position + 1);
                names.insert(value[start..].to_ascii_lowercase().into());
            }
        }
    }

    names
}

fn is_identifier_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 0x80
}

fn to_identifier(name: Word) -> Vec<u8> {
    let name = name.as_bytes();
    let start = name.iter().rposition(|byte| !is_identifier_byte(*byte)).map_or(0, |position| position + 1);

    name[start..].to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use pretty_assertions::assert_eq;

    use mago_allocator::LocalArena;
    use mago_codex::scanner::scan_program;
    use mago_codex::signature_builder::build_file_signature;
    use mago_database::file::FileType;
    use mago_names::resolver::NameResolver;
    use mago_php_version::PHPVersion;
    use mago_syntax::parser::parse_file;
    use mago_word::word;

    use super::*;

    fn file(contents: &str) -> File {
        File::new(Cow::Borrowed(b"a.php"), FileType::Host, None, Cow::Owned(contents.as_bytes().to_vec()))
    }

    fn scan(contents: &str) -> CodebaseMetadata {
        let arena = LocalArena::new();
        let file = file(contents);
        let program = parse_file(&arena, &file);
        let resolved_names = NameResolver::new(&arena).resolve(program);
        let mut codebase = scan_program(&arena, &file, program, &resolved_names, PHPVersion::LATEST);
        codebase.set_file_signature(file.id, build_file_signature(&file, program, &resolved_names));

        codebase
    }

    fn impact(original: &str, mutated: &str) -> Impact {
        Impact::between(&scan(original), &scan(mutated), &CodebaseMetadata::new())
    }

    fn symbols(names: &[&str], class_likes: &[&str]) -> Impact {
        Impact::Symbols(ChangedSymbols {
            names: names.iter().map(|name| name.as_bytes().to_vec()).collect(),
            class_likes: class_likes.iter().copied().map(word).collect(),
        })
    }

    #[test]
    fn impact_of_a_body_is_the_file() {
        assert_eq!(
            impact(
                "<?php function f(int $a) { $b = fn() => 1; return $a + 10; } class A { function m() { return 1; } }",
                "<?php function f(int $a) { $b = fn() => 100; return $a - 10; } class A { function m() { return 1; } }",
            ),
            Impact::File
        );
        assert_eq!(
            impact(
                "<?php $a = 1; $b = new class { function m() { return 1; } };",
                "<?php $a = 100; $b = new class { function m() { return 1; } };",
            ),
            Impact::File
        );
    }

    #[test]
    fn impact_of_a_signature_is_the_symbol() {
        assert_eq!(
            impact(
                "<?php namespace X; class A { public function getName() { return 1; } }",
                "<?php namespace X; class A { protected function getName() { return 1; } }",
            ),
            symbols(&["getname"], &["x\\a"])
        );
        assert_eq!(
            impact("<?php namespace X; function f($a = 1) {}", "<?php namespace X; function f($a = 2) {}"),
            symbols(&["f"], &[])
        );
    }

    #[test]
    fn impact_of_a_fact_from_a_body_is_the_symbol() {
        assert_eq!(
            impact(
                "<?php function is_text($a) { return is_string($a); }",
                "<?php function is_text($a) { return !is_string($a); }"
            ),
            symbols(&["is_text"], &[])
        );
        assert_eq!(
            impact("<?php class A { function m() { $this->hook(); } }", "<?php class A { function m() { } }",),
            symbols(&["hook"], &[])
        );
    }

    #[test]
    fn impact_of_a_throw_depends_on_the_purity() {
        let original = "<?php /** @pure */ function f(int $a) { if ($a > 1) { throw new E(); } return 1; }";
        let mutated = "<?php /** @pure */ function f(int $a) { if ($a > 1) { new E(); } return 1; }";

        assert_eq!(impact(original, mutated), symbols(&["f"], &[]));
        assert_eq!(impact(&original.replace("@pure", ""), &mutated.replace("@pure", "")), Impact::File);

        let mut codebase = scan(&original.replace("@pure", ""));
        for metadata in codebase.function_likes.values_mut() {
            metadata.flags |= MetadataFlags::MUTATION_FREE;
        }

        assert_eq!(
            Impact::between(&scan(&original.replace("@pure", "")), &scan(&mutated.replace("@pure", "")), &codebase),
            symbols(&["f"], &[])
        );
    }

    #[test]
    fn impact_of_a_throw_in_an_implicit_method_is_the_symbol() {
        let get_code = |kind: &str, name: &str, statement: &str| {
            format!("<?php {kind} A {{ /** @pure */ function {name}() {{ {statement}; return 1; }} }}")
        };
        let impact =
            |kind: &str, name: &str| impact(&get_code(kind, name, "throw new E()"), &get_code(kind, name, "new E()"));

        assert_eq!(impact("class", "offsetGet"), symbols(&["offsetget"], &["a"]));
        assert_eq!(impact("trait", "offsetGet"), Impact::Project);
        assert_eq!(impact("class", "__construct"), Impact::Project);
    }

    #[test]
    fn impact_of_a_call_to_the_parent_constructor_is_the_descendants() {
        assert_eq!(
            impact(
                "<?php class A extends B { function __construct() { parent::__construct(); f(); } }",
                "<?php class A extends B { function __construct() { f(); } }",
            ),
            symbols(&[], &["a"])
        );

        assert_eq!(
            impact(
                "<?php class A extends B { function __construct() { parent::__construct(); } }",
                "<?php class A extends B { function __construct() { } }",
            ),
            Impact::Project
        );
    }

    #[test]
    fn impact_of_other_declarations_is_the_project() {
        for (original, mutated) in [
            ("<?php class A { public function __get($a) {} }", "<?php class A { protected function __get($a) {} }"),
            ("<?php class A { public function current() {} }", "<?php class A { protected function current() {} }"),
            ("<?php define('A', 1);", "<?php define('A', 2);"),
            ("<?php define('A', 1);", "<?php "),
            ("<?php class A {} class_alias(A::class, 'B');", "<?php class A {} "),
            ("<?php $a = new class extends A {};", "<?php $a = null;"),
            ("<?php final class A {}", "<?php class A {}"),
            ("<?php class A { const B = 1; }", "<?php class A { const B = 2; }"),
            ("<?php trait A { const B = 1; }", "<?php trait A { const B = 2; }"),
            ("<?php interface A { const B = 0, C = 1; }", "<?php interface A { const B = 0, C = 2; }"),
            ("<?php enum A: int { case B = 1; }", "<?php enum A: int { case B = 2; }"),
            ("<?php class A { public $b = 1; }", "<?php class A { public $b = 2; }"),
        ] {
            assert_eq!(impact(original, mutated), Impact::Project, "{original}");
        }
    }

    #[test]
    fn identifier_index_finds_whole_names() {
        let files =
            ["<?php X\\getName();", "<?php $a->getname(...); GETNAME;", "<?php getNames();", "<?php ['A', 'getName'];"];
        let files = files.map(|contents| Arc::new(file(contents)));
        let texts = [vec![], vec![], vec!["getname"], vec!["name"]]
            .map(|names| names.into_iter().map(|name| name.as_bytes().into()).collect());
        let index = IdentifierIndex::new(&files, &texts);

        assert_eq!(index.get(b"getname"), [0, 1, 2, 3]);
        assert_eq!(index.get(b"name"), [3]);
        assert!(index.get(b"names").is_empty());
    }

    #[test]
    fn trait_aliases_add_every_other_name() {
        let codebase = scan(
            "<?php trait S { use T { foo as Bar; baz as current; } } class A { use S { bar as public qux; foo as private; } }",
        );
        let aliases = TraitAliases::new(&codebase);
        let extend = |name: &str| {
            let mut names = BTreeSet::from([name.as_bytes().to_vec()]);

            aliases
                .extend(&mut names)
                .then(|| names.iter().map(|name| String::from_utf8_lossy(name).into_owned()).collect::<Vec<_>>())
        };

        assert_eq!(extend("foo"), Some(vec!["bar".to_string(), "foo".to_string(), "qux".to_string()]));
        assert_eq!(extend("other"), Some(vec!["other".to_string()]));
        assert_eq!(extend("baz"), None);
    }
}
