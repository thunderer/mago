//! Check of the visibility mutants against the parents of their class-likes.
//!
//! PHP does not load a class if a method has a narrower visibility than the one in a parent class or an interface. A
//! visibility mutant of a class-like with parents is valid only if none of them has the method with the original
//! visibility. The parents can be in other files, so the check scans the project. The analyzer uses the same scans later.
//!
//! A method of a trait must also fit the class-likes that use the trait. The mutant is left out only if none of them can
//! load it. If the answer is unknown, the mutant stays.

use rayon::iter::IntoParallelRefIterator;
use rayon::iter::ParallelIterator;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::Arc;

use mago_allocator::LocalArena;
use mago_codex::metadata::CodebaseMetadata;
use mago_codex::metadata::class_like::ClassLikeMetadata;
use mago_codex::metadata::function_like::MethodMetadata;
use mago_codex::visibility::Visibility;
use mago_database::DatabaseReader;
use mago_database::ReadDatabase;
use mago_database::file::File;
use mago_database::file::FileId;
use mago_database::file::FileType;
use mago_mutator::mutant::Mutant;
use mago_mutator::mutated_file::MutatedFile;
use mago_names::resolver::NameResolver;
use mago_orchestrator::OrchestratorError;
use mago_php_version::PHPVersion;
use mago_prelude::Prelude;
use mago_syntax::parser::parse_file_with_settings;
use mago_syntax::settings::ParserSettings;
use mago_word::Word;

use crate::facts::AnalyzedProject;
use crate::host::JudgeSettings;
use crate::host::ProjectHost;
use crate::judge::scan_file;

/// The names that the scanner gives to the contracts of enums with a type. They are not classes of PHP.
const SYNTHETIC_PREFIX: &[u8] = b"__internal_do_not_use__";

/// The declarations of the project, before any inheritance is resolved.
pub struct ProjectScan {
    pub prelude: Prelude,
    pub files: HashMap<FileId, CodebaseMetadata>,
}

/// The result of the check of the visibility mutants.
pub struct HierarchyCheck {
    /// The declarations that the check needed, unless they come from an analyzed project.
    pub scan: Option<ProjectScan>,
    /// The number of mutants that are left out, because a parent of their class-like is not in the project.
    pub undecided: usize,
    /// The names of these parents, sorted and without duplicates.
    pub unknown_parents: Vec<String>,
}

/// Whether PHP can load the project with a narrower visibility of a method.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
enum Answer {
    Allowed,
    /// A class-like that can require the visibility is unknown.
    Unknown,
    Forbidden,
}

#[derive(Debug, Clone, Copy)]
struct ClassLike<'scan> {
    codebase: &'scan CodebaseMetadata,
    metadata: &'scan ClassLikeMetadata,
}

/// The methods with one name that a class-like gets from its traits.
#[derive(Debug, Default)]
struct TraitMethods {
    methods: Vec<(Visibility, bool)>,
    /// The traits that are unknown, each with the file that names it.
    unknown_traits: Vec<(Word, FileId)>,
}

struct Hierarchy<'scan> {
    files: HashMap<FileId, &'scan CodebaseMetadata>,
    php_version: PHPVersion,
    declarations: HashMap<Word, Vec<ClassLike<'scan>>>,
    aliases: HashMap<Word, Word>,
    trait_users: HashMap<Word, Vec<ClassLike<'scan>>>,
}

/// Accepts or drops the mutants that depend on the parents of their class-likes.
///
/// Returns `None` if there are no such mutants.
///
/// # Errors
///
/// Returns an [`OrchestratorError`] when the project cannot be loaded.
pub fn check_hierarchy(
    host: &dyn ProjectHost,
    settings: &JudgeSettings<'_>,
    mutated_files: &mut [MutatedFile],
    project: Option<&AnalyzedProject>,
) -> Result<Option<HierarchyCheck>, OrchestratorError> {
    if mutated_files.iter().all(|mutated_file| mutated_file.result.unchecked.is_empty()) {
        return Ok(None);
    }

    let (scan, scanned_files) = if project.is_none() { Some(ProjectScan::new(host, settings)?) } else { None }.unzip();
    let project_files = project.map(|project| &project.files).or(scanned_files.as_ref());
    let declarations = project.map(AnalyzedProject::get_declarations);
    let Some((builtin, files)) = declarations.or_else(|| scan.as_ref().map(ProjectScan::get_declarations)) else {
        return Ok(None);
    };
    let hierarchy = Hierarchy::new(builtin, files, settings.php_version);

    let (undecided, unknown_parents) = hierarchy.check_files(mutated_files);
    let unknown_parents = if unknown_parents.is_empty() {
        Vec::new()
    } else {
        let parser_settings = host.create_orchestrator().config.parser_settings;

        get_spellings(&unknown_parents, parser_settings, |file_id| {
            let file = project_files.and_then(|files| files.get(&file_id).ok());

            file.or_else(|| mutated_files.iter().map(|mutated| &mutated.file).find(|file| file.id == file_id).cloned())
        })
    };

    Ok(Some(HierarchyCheck { scan, undecided, unknown_parents }))
}

impl ProjectScan {
    /// Returns the declarations of the project, and its files.
    pub(crate) fn new(
        host: &dyn ProjectHost,
        settings: &JudgeSettings<'_>,
    ) -> Result<(Self, ReadDatabase), OrchestratorError> {
        let orchestrator = host.create_orchestrator();

        let database = orchestrator.load_database(settings.workspace, true, None, None)?;
        let files: Vec<_> = database.files().filter(|file| file.file_type != FileType::Builtin).collect();
        let files = files
            .par_iter()
            .map_init(LocalArena::new, |arena, file| {
                let (_, _, scan) = scan_file(arena, file, orchestrator.config.parser_settings, settings.php_version);
                arena.reset();

                (file.id, scan)
            })
            .collect();

        Ok((Self { prelude: host.load_prelude(), files }, database.read_only()))
    }

    /// Returns the declarations of PHP itself, and the ones of each file.
    fn get_declarations(&self) -> (&CodebaseMetadata, HashMap<FileId, &CodebaseMetadata>) {
        (&self.prelude.metadata, self.files.iter().map(|(&file_id, scan)| (file_id, scan)).collect())
    }
}

impl<'scan> Hierarchy<'scan> {
    fn new(
        builtin: &'scan CodebaseMetadata,
        files: HashMap<FileId, &'scan CodebaseMetadata>,
        php_version: PHPVersion,
    ) -> Self {
        let mut hierarchy = Self {
            files,
            php_version,
            declarations: HashMap::new(),
            aliases: HashMap::new(),
            trait_users: HashMap::new(),
        };

        let codebases: Vec<_> = std::iter::once(builtin).chain(hierarchy.files.values().copied()).collect();
        for codebase in codebases {
            for metadata in codebase.class_likes.values() {
                hierarchy.declarations.entry(metadata.name).or_default().push(ClassLike { codebase, metadata });
            }

            hierarchy
                .aliases
                .extend(codebase.class_like_alias_declarations().map(|(alias, target, _)| (alias, target)));
        }

        let class_likes: Vec<_> = hierarchy.declarations.values().flatten().copied().collect();
        for class_like in class_likes {
            for name in class_like.metadata.direct_trait_names() {
                hierarchy.trait_users.entry(hierarchy.resolve(name)).or_default().push(class_like);
            }
        }

        hierarchy
    }

    /// Accepts or drops the mutants that depend on the parents of their class-likes.
    ///
    /// Returns the number of mutants without a decision, and the unknown parents with a file that names each of them.
    fn check_files(&self, mutated_files: &mut [MutatedFile]) -> (usize, BTreeMap<Word, FileId>) {
        let mut undecided = 0;
        let mut unknown_parents = BTreeMap::new();
        for MutatedFile { file, result, .. } in mutated_files {
            result.check_hierarchy(|mutant| {
                let answer = self.check(file.id, mutant, &mut unknown_parents);
                undecided += usize::from(answer == Answer::Unknown);

                answer == Answer::Allowed
            });
        }

        (undecided, unknown_parents)
    }

    fn check(&self, file_id: FileId, mutant: &Mutant, unknown_parents: &mut BTreeMap<Word, FileId>) -> Answer {
        let Some(codebase) = self.files.get(&file_id).copied() else {
            return Answer::Unknown;
        };

        let method = codebase
            .function_likes
            .iter()
            .filter(|(_, function)| {
                function.span.file_id == file_id && function.span.has_offset(mutant.span.start.offset)
            })
            .filter_map(|(id, function)| Some((id, function.span, function.method_metadata.as_ref()?)))
            .min_by_key(|(_, span, _)| span.length());

        let Some((&(class, name), _, method)) = method else {
            return Answer::Unknown;
        };

        codebase.class_likes.get(&class).map_or(Answer::Unknown, |metadata| {
            let class_like = ClassLike { codebase, metadata };
            let answer = self.check_declaration(class_like, name, method.visibility, &mut HashSet::new());
            if answer != Answer::Unknown {
                return answer;
            }

            if metadata.kind.is_trait() {
                return Answer::Allowed;
            }

            for (parent, file_id) in
                self.find_unknown_parents(class_like, name, method.visibility).into_iter().flatten()
            {
                let known = unknown_parents.entry(parent).or_insert(file_id);
                *known = file_id.min(*known);
            }

            answer
        })
    }

    /// Checks a method with the given visibility that `class_like` has, from its own body or from a trait.
    fn check_declaration(
        &self,
        class_like: ClassLike<'scan>,
        name: Word,
        visibility: Visibility,
        visited: &mut HashSet<(Word, Word)>,
    ) -> Answer {
        let answer = self.check_parents(class_like, name, visibility);

        if answer != Answer::Forbidden && class_like.metadata.kind.is_trait() {
            answer.max(self.check_users(class_like, name, visibility, visited))
        } else {
            answer
        }
    }

    fn check_parents(&self, class_like: ClassLike<'scan>, name: Word, visibility: Visibility) -> Answer {
        match self.find_unknown_parents(class_like, name, visibility) {
            Some(unknown) if unknown.is_empty() => Answer::Allowed,
            Some(_) => Answer::Unknown,
            None => Answer::Forbidden,
        }
    }

    /// Returns the unknown class-likes that can require the visibility, each with the file that names it.
    ///
    /// Returns `None` if a known one requires it.
    fn find_unknown_parents(
        &self,
        class_like: ClassLike<'scan>,
        name: Word,
        visibility: Visibility,
    ) -> Option<Vec<(Word, FileId)>> {
        let mut unknown = Vec::new();
        let mut queue: Vec<_> = get_parents(class_like.metadata).collect();
        let mut visited = HashSet::new();

        while let Some((parent, file_id)) = queue.pop() {
            if !visited.insert(parent) {
                continue;
            }

            let parents = self.get_class_likes(parent);
            if parents.is_empty() {
                unknown.push((parent, file_id));
            }

            for &parent in parents {
                queue.extend(get_parents(parent.metadata));

                if let Some(method) = self.get_own_method(parent, name) {
                    let is_abstract = method.is_abstract || parent.metadata.kind.is_interface();
                    if requires(name, visibility, method.visibility, is_abstract) {
                        return None;
                    }

                    continue;
                }

                let inherited = self.get_trait_methods(parent, name, &mut Vec::new());
                if inherited.methods.iter().any(|&(other, is_abstract)| requires(name, visibility, other, is_abstract))
                {
                    return None;
                }

                unknown.extend(inherited.unknown_traits);
            }
        }

        Some(unknown)
    }

    /// Checks a method that `class_like` gets from a trait against the abstract methods of its other traits.
    ///
    /// PHP does so only for the traits that come first, but the metadata does not have their order.
    fn check_other_traits(&self, class_like: ClassLike<'scan>, name: Word, visibility: Visibility) -> Answer {
        let inherited = self.get_trait_methods(class_like, name, &mut Vec::new());
        let is_required =
            |&(other, is_abstract): &(Visibility, bool)| is_abstract && requires(name, visibility, other, is_abstract);

        if !inherited.unknown_traits.is_empty() || inherited.methods.iter().any(is_required) {
            Answer::Unknown
        } else {
            Answer::Allowed
        }
    }

    /// Checks the class-likes that get the method from the trait. One that can load it is enough.
    fn check_users(
        &self,
        r#trait: ClassLike<'scan>,
        name: Word,
        visibility: Visibility,
        visited: &mut HashSet<(Word, Word)>,
    ) -> Answer {
        let trait_name = r#trait.metadata.name;
        if !visited.insert((trait_name, name)) {
            return Answer::Unknown;
        }

        let users = self.trait_users.get(&trait_name).map_or(&[][..], Vec::as_slice);
        let answer = users
            .iter()
            .filter_map(|&user| {
                let is_trait = |name| self.resolve(name) == trait_name;
                let aliases = user.metadata.get_trait_alias_map().iter();
                let aliases = aliases.filter(|&(_, original)| *original == name).map(|(alias, _)| *alias);

                std::iter::once(name)
                    .chain(aliases)
                    .filter(|alias| {
                        let adaptation = user.metadata.get_trait_method_adaptation(name, *alias, is_trait);

                        adaptation == Some(None) && self.get_own_method(user, *alias).is_none()
                    })
                    .map(|name| {
                        self.check_declaration(user, name, visibility, visited)
                            .max(self.check_other_traits(user, name, visibility))
                    })
                    .max()
            })
            .min()
            .unwrap_or(Answer::Allowed);

        visited.remove(&(trait_name, name));

        answer
    }

    fn get_trait_methods(&self, class_like: ClassLike<'scan>, name: Word, path: &mut Vec<Word>) -> TraitMethods {
        let mut result = TraitMethods::default();
        let metadata = class_like.metadata;
        if path.contains(&metadata.name) {
            return result;
        }

        path.push(metadata.name);
        let original = metadata.get_trait_alias_map().get(&name).copied();

        for trait_name in metadata.direct_trait_names() {
            let traits = self.get_class_likes(trait_name);
            if traits.is_empty() {
                result.unknown_traits.push((trait_name, metadata.span.file_id));
            }

            for &r#trait in traits {
                let is_trait = |name| self.resolve(name) == r#trait.metadata.name;

                for source in std::iter::once(name).chain(original) {
                    let Some(adapted) = metadata.get_trait_method_adaptation(source, name, is_trait) else {
                        continue;
                    };

                    if let Some(method) = self.get_own_method(r#trait, source) {
                        result.methods.push((adapted.unwrap_or(method.visibility), method.is_abstract));

                        continue;
                    }

                    let nested = self.get_trait_methods(r#trait, source, path);
                    result.unknown_traits.extend(nested.unknown_traits);
                    result.methods.extend(
                        nested
                            .methods
                            .into_iter()
                            .map(|(visibility, is_abstract)| (adapted.unwrap_or(visibility), is_abstract)),
                    );
                }
            }
        }

        path.pop();

        result
    }

    /// Returns a method that the body of `class_like` declares.
    fn get_own_method(&self, class_like: ClassLike<'scan>, name: Word) -> Option<&'scan MethodMetadata> {
        let ClassLike { codebase, metadata } = class_like;
        if metadata.pseudo_methods.contains(&name) || metadata.static_pseudo_methods.contains(&name) {
            return None;
        }

        codebase
            .function_likes
            .get(&(metadata.name, name))
            .filter(|function| function.is_available_in_version(self.php_version))
            .and_then(|function| function.method_metadata.as_ref())
    }

    fn get_class_likes(&self, name: Word) -> &[ClassLike<'scan>] {
        self.declarations.get(&self.resolve(name)).map_or(&[], Vec::as_slice)
    }

    fn resolve(&self, name: Word) -> Word {
        if self.declarations.contains_key(&name) { name } else { self.aliases.get(&name).copied().unwrap_or(name) }
    }
}

/// Returns the names of the parent class and the interfaces, with the file of the class-like.
fn get_parents(metadata: &ClassLikeMetadata) -> impl Iterator<Item = (Word, FileId)> + '_ {
    metadata
        .direct_parent_class
        .into_iter()
        .chain(metadata.direct_parent_interfaces.iter().copied())
        .filter(|name| !name.as_bytes().starts_with(SYNTHETIC_PREFIX))
        .map(|name| (name, metadata.span.file_id))
}

/// Returns the sorted names as their files write them, because the declarations have them only in lowercase.
fn get_spellings(
    names: &BTreeMap<Word, FileId>,
    parser_settings: ParserSettings,
    get_file: impl Fn(FileId) -> Option<Arc<File>>,
) -> Vec<String> {
    let mut arena = LocalArena::new();
    let mut spellings: Vec<_> = names
        .iter()
        .map(|(name, &file_id)| {
            let spelling = get_file(file_id).and_then(|file| {
                let program = parse_file_with_settings(&arena, &file, parser_settings);
                let resolved_names = NameResolver::new(&arena).resolve(program);

                resolved_names
                    .iter()
                    .filter(|(_, _, spelling, _)| spelling.eq_ignore_ascii_case(name.as_bytes()))
                    .min_by_key(|(start, ..)| *start)
                    .map(|(_, _, spelling, _)| String::from_utf8_lossy(spelling).into_owned())
            });
            arena.reset();

            spelling.unwrap_or_else(|| name.to_string())
        })
        .collect();
    spellings.sort_unstable();

    spellings
}

/// Determines whether a method that a child overrides forbids a narrower visibility than `visibility`.
///
/// PHP compares constructors only with abstract ones.
fn requires(name: Word, visibility: Visibility, other: Visibility, is_abstract: bool) -> bool {
    let is_as_wide = other.is_public() || (visibility.is_protected() && other.is_protected());

    is_as_wide && (is_abstract || name.as_bytes() != b"__construct")
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use pretty_assertions::assert_eq;

    use mago_mutator::mutated_file::generate_all;
    use mago_mutator::registry::MutatorRegistry;

    use crate::PRELUDE;

    use super::*;

    /// Returns the methods with an accepted mutant, the number of mutants without a decision, and the unknown parents.
    fn check_with_names(files: &[&str]) -> (Vec<String>, usize, Vec<String>) {
        let files: Vec<_> = files
            .iter()
            .enumerate()
            .map(|(number, code)| {
                let name = format!("{number}.php").into_bytes();

                Arc::new(File::ephemeral(Cow::Owned(name), Cow::Owned(format!("<?php {code}").into_bytes())))
            })
            .collect();

        let arena = LocalArena::new();
        let scan = ProjectScan {
            prelude: PRELUDE.clone(),
            files: files
                .iter()
                .map(|file| (file.id, scan_file(&arena, file, ParserSettings::default(), PHPVersion::LATEST).2))
                .collect(),
        };
        let (builtin, files_by_id) = scan.get_declarations();
        let hierarchy = Hierarchy::new(builtin, files_by_id, PHPVersion::LATEST);
        let registry = MutatorRegistry::build(&["reduce-visibility"].into());
        let mut mutated_files =
            generate_all(files.clone(), &registry, PHPVersion::LATEST, ParserSettings::default(), || {});
        let (undecided, unknown_parents) = hierarchy.check_files(&mut mutated_files);
        let unknown_parents = get_spellings(&unknown_parents, ParserSettings::default(), |file_id| {
            files.iter().find(|file| file.id == file_id).cloned()
        });

        let mut methods = Vec::new();
        for MutatedFile { file, result, .. } in &mutated_files {
            methods.extend(result.mutants.iter().map(|mutant| {
                let rest = String::from_utf8_lossy(&file.contents[mutant.span.start.offset as usize..]);
                let name = rest.split("function ").nth(1).and_then(|rest| rest.split('(').next());

                name.unwrap_or_default().to_string()
            }));
        }

        (methods, undecided, unknown_parents)
    }

    /// Returns the methods with an accepted mutant, and the number of mutants without a decision.
    fn check(files: &[&str]) -> (Vec<String>, usize) {
        let (methods, undecided, _) = check_with_names(files);

        (methods, undecided)
    }

    fn assert_accepted(files: &[&str], methods: &[&str]) {
        assert_eq!(check(files), (methods.iter().map(ToString::to_string).collect(), 0), "{files:?}");
    }

    #[test]
    fn hierarchy_keeps_the_visibility_of_interfaces() {
        let interface = "interface J { public function f(); } interface I extends J {}";

        assert_accepted(&[interface, "class A implements I { public function F() {} public function g() {} }"], &["g"]);
        assert_accepted(&[interface, "enum A implements I { public function f() {} public function g() {} }"], &["g"]);
        assert_accepted(
            &[interface, "new class implements I { public function f() {} public function g() {} };"],
            &["g"],
        );
        assert_accepted(
            &[interface, "abstract class P implements I {}", "class A extends P { public function f() {} }"],
            &[],
        );
        assert_accepted(
            &["class A implements \\Countable { public function count(): int { return 1; } function g() {} }"],
            &["g"],
        );
        assert_accepted(&["enum A: int { case B = 1; public function g() {} }"], &["g"]);
    }

    #[test]
    fn hierarchy_keeps_the_visibility_of_parent_classes() {
        let child = "class A extends P { public function f() {} }";
        assert_accepted(&["abstract class P { abstract public function f(); }", child], &[]);
        assert_accepted(&["final class P { private function f() {} }", child], &["f"]);
        assert_accepted(&["abstract class P { abstract protected function f(); }", child], &["f"]);
        assert_accepted(&["/** @method f() */ class P {}", child], &["f"]);

        let child = "class A extends P { protected function f() {} }";
        assert_accepted(&["abstract class P { abstract protected function f(); }", child], &[]);
        assert_accepted(&["final class P { private function f() {} }", child], &["f"]);
    }

    #[test]
    fn hierarchy_compares_only_abstract_constructors() {
        let r#trait = "trait T { public function f() {} }";
        let child = "class A extends P { use T { f as __construct; } }";

        assert_accepted(&[r#trait, "class P { public function __construct() {} }", child], &["f"]);
        assert_accepted(&[r#trait, "abstract class P { abstract public function __construct(); }", child], &[]);
    }

    #[test]
    fn hierarchy_sees_the_traits_of_parent_classes() {
        let child = "class A extends P { public function f() {} }";
        let abstract_trait = "trait T { abstract public function f(); abstract public function e(); }";

        assert_accepted(&[abstract_trait, "abstract class P { use T; }", child], &[]);
        assert_accepted(&[abstract_trait, "abstract class P { use T { f as protected; } }", child], &["f"]);
        assert_accepted(&[abstract_trait, "trait S { use T; }", "abstract class P { use S; }", child], &[]);
        assert_accepted(&[abstract_trait, "class A { use T; public function f() {} }"], &["f"]);
        assert_accepted(
            &["trait T { abstract public function e(); }", "abstract class P { use T { e as f; } }", child],
            &[],
        );
    }

    #[test]
    fn hierarchy_checks_the_classes_that_use_a_trait() {
        let base = "trait B { abstract private function b(); } interface I { public function f(); }";
        let r#trait = "trait T { use B; public function f() {} }";

        assert_accepted(&[base, r#trait], &["f"]);
        assert_accepted(&[base, r#trait, "class A implements I { use T; }"], &[]);
        assert_accepted(&[base, r#trait, "class A implements I { use T; }", "class C { use T; }"], &["f"]);
        assert_accepted(&[base, r#trait, "trait S { use T; }", "class A implements I { use S; }"], &[]);
        assert_accepted(&[base, r#trait, "class A implements I { use T { f as public; } }"], &["f"]);
        assert_accepted(
            &[base, r#trait, "interface G { public function g(); }", "class A implements G { use T { f as g; } }"],
            &[],
        );
    }

    #[test]
    fn hierarchy_checks_the_classes_that_use_a_trait_without_traits() {
        let interface = "interface I { public function f(); }";
        let r#trait = "trait T { public function f() {} protected function g() {} }";

        assert_accepted(&[interface, r#trait], &["f", "g"]);
        assert_accepted(&[interface, r#trait, "class A implements I { use T; }"], &["g"]);
        assert_accepted(&[interface, r#trait, "class A implements I { use T; }", "class C { use T; }"], &["f", "g"]);
        assert_accepted(
            &[r#trait, "abstract class P { abstract protected function g(); } class A extends P { use T; }"],
            &["f"],
        );
        assert_accepted(&[r#trait, "class A extends Unknown { use T; }"], &["f", "g"]);
        assert_accepted(&[r#trait, "trait S { use T; }", "class A extends Unknown { use S; }"], &["f", "g"]);
        assert_accepted(&[r#trait, "class A { use T, Unknown; }"], &["f", "g"]);
        assert_accepted(&[interface, r#trait, "class A extends Unknown implements I { use T; }"], &["g"]);
        assert_accepted(&[r#trait, "class A extends Unknown { use T; }", "class C { use T; }"], &["f", "g"]);
        assert_eq!(
            check(&["trait T { public function f() { new class extends Unknown { public function g() {} }; } }"]),
            (vec!["f".to_string()], 1)
        );
    }

    #[test]
    fn hierarchy_knows_the_trait_of_an_adaptation() {
        let interfaces = "interface I { public function f(); } interface G { public function g(); }";
        let r#trait = "trait T { public function f() {} }";
        let other = "trait S { public function f() {} }";
        let check_user = |user: &str, methods: &[&str]| assert_accepted(&[interfaces, r#trait, user], methods);
        let check_both = |user: &str, methods: &[&str]| assert_accepted(&[interfaces, r#trait, other, user], methods);

        check_user("class A implements I { use T { T::f as public; } }", &["f"]);
        check_user("class A implements I { use T { \\T::F as public; } }", &["f"]);
        check_user("class A implements I { use T { T::f as final; } }", &[]);
        check_user("class_alias('T', 'X'); class A implements I { use T { X::f as public; } }", &["f"]);
        check_both("class A implements G { use T, S { T::f insteadof S; S::f as g; T::f as public; } }", &["f"]);
        check_both("class A implements G { use T, S { T::f insteadof S; T::f as g; } }", &["f"]);
        check_both("class A { use T, S { T::f insteadof S; S::f as g; } }", &["f", "f"]);
    }

    #[test]
    fn hierarchy_knows_the_trait_of_an_adaptation_in_a_parent_class() {
        let child = "class A extends P { public function f() {} }";
        let r#trait = "trait T { abstract public function f(); abstract public function e(); }";
        let other = "trait S { abstract protected function e(); }";
        let check_parent = |parent: &str, methods: &[&str]| assert_accepted(&[r#trait, other, parent, child], methods);

        check_parent("abstract class P { use T { T::f as protected; } }", &["f"]);
        check_parent("abstract class P { use T { T::f as public; } }", &[]);

        let r#trait = "trait T { abstract public function e(); }";
        let check_parent = |parent: &str, methods: &[&str]| assert_accepted(&[r#trait, other, parent, child], methods);

        check_parent("abstract class P { use T, S { T::e insteadof S; S::e as f; } }", &["f"]);
        check_parent("abstract class P { use T, S { T::e insteadof S; T::e as f; } }", &[]);
    }

    #[test]
    fn hierarchy_counts_the_mutants_with_unknown_parents() {
        let methods = "public function f() {} protected function g() {}";

        assert_eq!(check(&[&format!("class A extends Unknown {{ {methods} }}")]), (Vec::new(), 2));
        assert_eq!(check(&[&format!("class A implements Unknown {{ {methods} }}")]), (vec!["g".to_string()], 1));
        assert_eq!(
            check(&[
                "interface I { public function f(); }",
                "class A extends Unknown implements I { function f() {} }"
            ]),
            (Vec::new(), 0)
        );
    }

    #[test]
    fn hierarchy_names_the_unknown_parents() {
        let check_names = |files: &[&str], names: &[&str]| {
            assert_eq!(check_with_names(files).2, names, "{files:?}");
        };

        check_names(
            &[
                "namespace App; use Vendor\\TestCase as Base; class A extends Base implements \\Vendor\\Api, Local { \
                 public function f() {} public function g() {} }",
                "namespace App; class B extends \\Vendor\\TestCase { public function f() {} }",
                "namespace Zoo; class C extends D { public function f() {} }",
                "namespace Zoo; class D { use Missing; }",
            ],
            &["App\\Local", "Vendor\\Api", "Vendor\\TestCase", "Zoo\\Missing"],
        );
        check_names(
            &["class A extends B { public function f() {} }", "class B extends Unknown { public function f() {} }"],
            &["Unknown"],
        );
        check_names(
            &[
                "interface I { public function f(); }",
                "class A extends Unknown implements I { public function f() {} }",
                "trait T { public function f() {} } class C extends Unknown { use T; }",
            ],
            &[],
        );
    }
}
