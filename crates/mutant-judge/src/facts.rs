//! What the analyzer knows about the project, for the mutators.
//!
//! The project is analyzed once, before the mutants exist. The mutators read its declarations and the types of its
//! expressions, and the judge compares the mutants with the same analysis.

use std::collections::HashMap;
use std::collections::HashSet;

use mago_allocator::LocalArena;
use mago_analyzer::artifacts::AnalysisArtifacts;
use mago_codex::metadata::CodebaseMetadata;
use mago_codex::metadata::class_like::ClassLikeMetadata;
use mago_codex::metadata::function_like::FunctionLikeMetadata;
use mago_codex::ttype::atomic::TAtomic;
use mago_codex::ttype::atomic::object::TObject;
use mago_codex::ttype::atomic::scalar::TScalar;
use mago_codex::ttype::atomic::scalar::float::TFloat;
use mago_codex::ttype::atomic::scalar::string::TString;
use mago_codex::ttype::union::TUnion;
use mago_database::DatabaseReader;
use mago_database::ReadDatabase;
use mago_database::file::File;
use mago_database::file::FileId;
use mago_mutator::facts::Callee;
use mago_mutator::facts::Facts;
use mago_mutator::facts::Kind;
use mago_mutator::facts::Parameter;
use mago_mutator::facts::Type;
use mago_mutator::mutator::call::get_requested_class;
use mago_names::ResolvedNames;
use mago_names::resolver::NameResolver;
use mago_orchestrator::OrchestratorError;
use mago_span::Span;
use mago_syntax::cst::Call;
use mago_syntax::cst::DeclareBody;
use mago_syntax::cst::Expression;
use mago_syntax::cst::FunctionLikeParameter;
use mago_syntax::cst::Hint;
use mago_syntax::cst::Literal;
use mago_syntax::cst::Node;
use mago_syntax::cst::Statement;
use mago_syntax::parser::parse_file_with_settings;
use mago_word::Word;
use mago_word::ascii_lowercase_word;

use crate::analyzer::FileAnalysis;
use crate::analyzer::Project;
use crate::analyzer::create_policy;
use crate::hierarchy::ProjectScan;
use crate::host::JudgeSettings;
use crate::host::ProjectHost;
use crate::impact::is_synthetic;

/// The methods that PHP adds to an enum.
const ENUM_METHODS: &[&[u8]] = &[b"cases", b"from", b"tryFrom"];

/// The types of the expressions of a file, by the start and the end of the expression.
pub(crate) type ExpressionTypes = HashMap<(u32, u32), ExpressionType>;

/// What the analyzer knows about the value of an expression.
pub(crate) struct ExpressionType {
    r#type: Type,
    /// Whether the type comes from a docblock.
    is_from_docblock: bool,
}

/// The analysis of the project without mutants.
pub struct AnalyzedProject {
    pub(crate) project: Project,
    pub(crate) types: HashMap<FileId, ExpressionTypes>,
    /// The declarations of the files that the analyzer does not check.
    pub(crate) other_scans: HashMap<FileId, CodebaseMetadata>,
    /// The files that the analyzer checks or reads.
    pub(crate) files: ReadDatabase,
}

/// What PHP loads together with a file, by the names in lowercase.
struct Load {
    ancestors: Vec<Word>,
    requests: Vec<Word>,
}

/// The facts about the files of an analyzed project.
pub struct ProjectFacts<'project> {
    project: &'project AnalyzedProject,
}

impl AnalyzedProject {
    /// Analyzes the project without mutants, and keeps the types of the expressions in the files to mutate.
    ///
    /// Returns `None` if the project has analyzer extensions, because the types can depend on them.
    ///
    /// # Errors
    ///
    /// Returns an [`OrchestratorError`] when the project cannot be loaded or analyzed.
    pub fn create(
        host: &dyn ProjectHost,
        settings: &JudgeSettings<'_>,
        files_to_mutate: &HashSet<FileId>,
    ) -> Result<Option<Self>, OrchestratorError> {
        if host.has_analyzer_extensions() {
            tracing::warn!("The mutators use no types, because the project has analyzer extensions.");

            return Ok(None);
        }

        let mut orchestrator = host.create_orchestrator();
        orchestrator.add_exclude_patterns(settings.analyzer.excludes.iter());

        let mut database = orchestrator.load_database(settings.workspace, true, None, None)?;
        let file_ids: HashSet<_> = database.files().map(|file| file.id).collect();
        let (ProjectScan { prelude, files: scans }, _) = ProjectScan::new(host, settings)?;
        database.merge_base(prelude.database);
        let files = database.read_only();

        let (known_scans, other_scans) = scans.into_iter().partition(|(file_id, _)| file_ids.contains(file_id));
        let (project, types) = Project::with_types(
            FileAnalysis::new(&orchestrator),
            create_policy(host, settings, orchestrator.config.parser_settings),
            database.read_only(),
            prelude.metadata,
            known_scans,
            files_to_mutate,
            true,
        )?;

        Ok(Some(Self { project, types, other_scans, files }))
    }

    /// Returns the declarations of PHP itself, and the ones of each file.
    pub(crate) fn get_declarations(&self) -> (&CodebaseMetadata, HashMap<FileId, &CodebaseMetadata>) {
        let project = &self.project;
        let scans = project.scan_positions.iter().map(|(&file_id, &position)| (file_id, &project.scans[position]));
        let other_scans = self.other_scans.iter().map(|(&file_id, scan)| (file_id, scan));

        (&project.builtin, scans.chain(other_scans).collect())
    }
}

impl<'project> ProjectFacts<'project> {
    #[must_use]
    pub const fn new(project: &'project AnalyzedProject) -> Self {
        Self { project }
    }

    const fn codebase(&self) -> &'project CodebaseMetadata {
        &self.project.project.codebase
    }

    /// Determines whether no other file declares something with the same name.
    fn is_certain(&self, span: Span) -> bool {
        !self.project.project.contested_files.contains(&span.file_id)
    }

    fn get_class(&self, name: &[u8]) -> Option<&'project ClassLikeMetadata> {
        self.codebase().get_class_like(name).filter(|class| self.is_certain(class.span))
    }

    fn get_function(&self, callee: &Callee<'_>) -> Option<&'project FunctionLikeMetadata> {
        let builtin = &self.project.project.builtin;

        [callee.name, callee.fallback]
            .into_iter()
            .find_map(|name| builtin.get_function(name).or_else(|| self.codebase().get_function(name)))
            .filter(|function| self.is_certain(function.span))
    }

    /// Returns the file that declares a class-like, or one of them if all of them have the same contents.
    fn find_declaring_file<'scan>(
        &self,
        scans: &HashMap<FileId, &'scan CodebaseMetadata>,
        name: Word,
    ) -> Option<(&'project File, &'scan CodebaseMetadata)> {
        let mut files = scans.iter().filter(|(_, scan)| declares_class_like(scan, name));
        let (file_id, scan) = files.next()?;
        let file = self.project.files.get_ref(file_id).ok()?;
        let is_same = |file_id| self.project.files.get_ref(file_id).is_ok_and(|other| other.contents == file.contents);

        files.all(|(file_id, _)| is_same(file_id)).then_some((file, *scan))
    }

    /// Returns what PHP loads with the file of a class-like, if the file has only the class-like and requests to load
    /// other ones, and if PHP reports nothing when it compiles the parameters.
    ///
    /// The autoloader finds a file by the name of one class-like, so other declarations can need the request.
    fn get_load(&self, file: &File, scan: &CodebaseMetadata, name: Word) -> Option<Load> {
        let class_like = scan.class_likes.get(&name)?;
        if scan.class_likes.keys().any(|&other| other != name && !is_synthetic(other)) {
            return None;
        }

        let arena = LocalArena::new();
        let program = parse_file_with_settings(&arena, file, self.project.project.analysis.parser_settings);
        let resolved_names = NameResolver::new(&arena).resolve(program);

        let mut requests = Vec::new();
        if program.has_errors()
            || !collect_requests(program.statements.as_slice(), &resolved_names, &mut requests)
            || has_deprecated_parameter(Node::Program(program))
        {
            return None;
        }

        Some(Load { ancestors: get_ancestors(class_like).collect(), requests })
    }
}

impl std::fmt::Debug for ProjectFacts<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProjectFacts").finish_non_exhaustive()
    }
}

impl Facts for ProjectFacts<'_> {
    fn get_type(&self, expression: Span) -> Option<Type> {
        let types = self.project.types.get(&expression.file_id)?;

        Some(types.get(&(expression.start.offset, expression.end.offset))?.r#type.clone())
    }

    fn is_type_from_docblock(&self, expression: Span) -> bool {
        self.project
            .types
            .get(&expression.file_id)
            .and_then(|types| types.get(&(expression.start.offset, expression.end.offset)))
            .is_some_and(|expression| expression.is_from_docblock)
    }

    fn get_parameters(&self, callee: &Callee<'_>) -> Option<Vec<Parameter>> {
        let parameters = self.get_function(callee)?.parameters.iter().map(|parameter| {
            let name = parameter.name.0.as_bytes();

            Parameter {
                name: name.strip_prefix(b"$").unwrap_or(name).to_vec(),
                is_variadic: parameter.flags.is_variadic(),
                is_by_reference: parameter.flags.is_by_reference(),
                r#type: parameter.get_type_metadata().and_then(|metadata| convert(&metadata.type_union)),
            }
        });

        Some(parameters.collect())
    }

    fn has_child_class(&self, name: &[u8]) -> Option<bool> {
        let codebase = self.codebase();
        let class = self.get_class(name).filter(|class| class.kind.is_class())?;
        let children = codebase.get_class_descendants(class.name.as_bytes());

        Some(children.iter().any(|child| codebase.get_class_like(child.as_bytes()).is_some()))
    }

    fn is_subclass(&self, class: &[u8], ancestor: &[u8]) -> bool {
        class.eq_ignore_ascii_case(ancestor)
            || self
                .get_class(class)
                .is_some_and(|class| self.codebase().is_instance_of(class.name.as_bytes(), ancestor))
    }

    fn is_built_in(&self, callee: &Callee<'_>) -> bool {
        self.get_function(callee).is_some_and(|function| function.flags.is_built_in())
    }

    fn is_pure(&self, callee: &Callee<'_>) -> bool {
        self.get_function(callee).is_some_and(|function| {
            let writes_argument = function.parameters.iter().any(|parameter| parameter.flags.is_by_reference());

            !writes_argument && (function.flags.is_pure() || function.flags.is_mutation_free())
        })
    }

    fn loads_only_declarations(&self, class: &[u8]) -> bool {
        let (builtin, scans) = self.project.get_declarations();
        let version = self.project.project.analysis.settings.version;
        let class = ascii_lowercase_word(class);
        let mut names = vec![class];
        let mut visited_names = HashSet::new();
        let mut methods = HashSet::new();
        let mut builtin_methods = HashSet::new();

        while let Some(name) = names.pop() {
            if !visited_names.insert(name) {
                continue;
            }

            let builtin =
                builtin.class_likes.get(&name).filter(|class_like| class_like.is_available_in_version(version));
            let is_declared = scans.values().any(|scan| declares_class_like(scan, name));
            if let Some(class_like) = builtin {
                if is_declared || name == class {
                    return false;
                }

                builtin_methods
                    .extend(class_like.methods.iter().copied().filter(|name| name.as_bytes() != b"__construct"));
                names.extend(get_ancestors(class_like));
                continue;
            }

            let load = self
                .find_declaring_file(&scans, name)
                .and_then(|(file, scan)| Some((self.get_load(file, scan, name)?, scan.class_likes.get(&name)?)));
            let Some((load, class_like)) = load.filter(|(load, _)| name != class || load.requests.is_empty()) else {
                return false;
            };

            let is_enum = class_like.kind.is_enum();
            methods.extend(class_like.methods.iter().copied().filter(|name| {
                !is_enum || !ENUM_METHODS.iter().any(|method| name.as_bytes().eq_ignore_ascii_case(method))
            }));
            names.extend(load.ancestors);
            names.extend(load.requests);
        }

        methods.is_disjoint(&builtin_methods)
    }
}

/// Returns the types of the expressions that an analysis leaves behind.
pub(crate) fn collect_types(artifacts: &AnalysisArtifacts) -> ExpressionTypes {
    let types = artifacts.expression_types.iter().filter_map(|(range, r#type)| {
        let expression = ExpressionType { r#type: convert(r#type)?, is_from_docblock: r#type.from_docblock() };

        Some((*range, expression))
    });

    types.collect()
}

/// Returns the names of the parents, interfaces, and traits in the declaration of a class-like, in lowercase.
fn get_ancestors(class_like: &ClassLikeMetadata) -> impl Iterator<Item = Word> + '_ {
    let parents = class_like.direct_parent_class.into_iter().chain(class_like.direct_parent_interfaces.iter().copied());

    parents.chain(class_like.direct_trait_names()).map(|name| ascii_lowercase_word(name.as_bytes()))
}

/// Determines whether PHP can report a deprecated parameter when it compiles a file: an optional one before a required
/// one, or one with the default value `null` and a type without `null`.
fn has_deprecated_parameter(node: Node<'_, '_>) -> bool {
    if let Node::FunctionLikeParameterList(list) = node {
        let is_optional = |parameter: &FunctionLikeParameter<'_>| parameter.default_value.is_some();
        let is_required = |parameter: &FunctionLikeParameter<'_>| !is_optional(parameter) && !parameter.is_variadic();
        let last_required = list.parameters.iter().rposition(is_required);
        let is_deprecated = |(index, parameter): (usize, &FunctionLikeParameter<'_>)| {
            let has_null = parameter
                .default_value
                .as_ref()
                .is_some_and(|default| matches!(default.value, Expression::Literal(Literal::Null(_))));

            (is_optional(parameter) && last_required.is_some_and(|required| index < required))
                || (has_null && parameter.hint.as_ref().is_some_and(|hint| !accepts_null_by_name(hint)))
        };

        if list.parameters.iter().enumerate().any(is_deprecated) {
            return true;
        }
    }

    let mut has_parameter = false;
    node.visit_children(|child| has_parameter = has_parameter || has_deprecated_parameter(child));

    has_parameter
}

/// Determines whether a type in the code names `null`, or is `mixed`.
fn accepts_null_by_name(hint: &Hint<'_>) -> bool {
    match hint {
        Hint::Null(_) | Hint::Nullable(_) | Hint::Mixed(_) => true,
        Hint::Parenthesized(hint) => accepts_null_by_name(hint.hint),
        Hint::Union(union) => accepts_null_by_name(union.left) || accepts_null_by_name(union.right),
        _ => false,
    }
}

/// Determines whether the declarations of a file have a class-like, or an alias of one, with a name in lowercase.
fn declares_class_like(scan: &CodebaseMetadata, name: Word) -> bool {
    scan.class_likes.contains_key(&name)
        || scan.patch_class_likes.contains_key(&name)
        || scan.class_like_alias_declarations().any(|(alias, ..)| alias == name)
}

/// Collects the classes that statements such as `class_exists(A::class);` load.
///
/// Returns whether all other statements only declare a class-like. PHP can report a trait with the attribute
/// `Deprecated` when it loads a class that uses the trait.
fn collect_requests<'arena>(
    statements: &[Statement<'arena>],
    resolved_names: &ResolvedNames<'arena>,
    requests: &mut Vec<Word>,
) -> bool {
    statements.iter().all(|statement| match statement {
        Statement::OpeningTag(_)
        | Statement::ClosingTag(_)
        | Statement::Noop(_)
        | Statement::Use(_)
        | Statement::Class(_)
        | Statement::Interface(_)
        | Statement::Enum(_) => true,
        Statement::Trait(r#trait) => r#trait.attribute_lists.is_empty(),
        Statement::Namespace(namespace) => {
            collect_requests(namespace.statements().as_slice(), resolved_names, requests)
        }
        Statement::Declare(declare) => match &declare.body {
            DeclareBody::Statement(statement) => {
                collect_requests(std::slice::from_ref(*statement), resolved_names, requests)
            }
            DeclareBody::ColonDelimited(body) => collect_requests(body.statements.as_slice(), resolved_names, requests),
        },
        Statement::Expression(statement) => {
            let class = match statement.expression {
                Expression::Call(Call::Function(call)) => get_requested_class(resolved_names, call),
                _ => None,
            };
            requests.extend(class.map(ascii_lowercase_word));

            class.is_some()
        }
        _ => false,
    })
}

/// Returns the values of a type, or `None` if a part of the type is not resolved, or if it has no values.
fn convert(r#type: &TUnion) -> Option<Type> {
    let mut kinds = Vec::with_capacity(r#type.types.len());
    for atomic in r#type.types.as_ref() {
        push_kinds(atomic, &mut kinds)?;
    }

    (!kinds.is_empty()).then(|| Type::new(kinds))
}

fn push_kinds(atomic: &TAtomic, kinds: &mut Vec<Kind>) -> Option<()> {
    const ANY_NUMBER: [Kind; 2] = [Kind::ANY_INTEGER, Kind::Float(None)];
    const ANY_BOOLEAN: [Kind; 2] = [Kind::True, Kind::False];

    match atomic {
        TAtomic::Null | TAtomic::Void => kinds.push(Kind::Null),
        TAtomic::Scalar(scalar) => match scalar {
            TScalar::Generic => {
                kinds.extend(ANY_NUMBER);
                kinds.extend(ANY_BOOLEAN);
                kinds.push(Kind::ANY_STRING);
            }
            TScalar::Numeric => {
                kinds.extend(ANY_NUMBER);
                kinds.push(Kind::String { can_be_empty: false, can_be_zero: true, is_numeric: true });
            }
            TScalar::ArrayKey => kinds.extend([Kind::ANY_INTEGER, Kind::ANY_STRING]),
            TScalar::Bool(boolean) => match boolean.value {
                Some(true) => kinds.push(Kind::True),
                Some(false) => kinds.push(Kind::False),
                None => kinds.extend(ANY_BOOLEAN),
            },
            TScalar::Integer(integer) => {
                let (from, to) = integer.get_bounds();

                kinds.push(Kind::Integer(from.unwrap_or(i64::MIN), to.unwrap_or(i64::MAX)));
            }
            TScalar::Float(TFloat::Literal(value)) => kinds.push(Kind::Float(Some(value.0))),
            TScalar::Float(_) => kinds.push(Kind::Float(None)),
            TScalar::String(string) => kinds.push(convert_string(string)),
            TScalar::ClassLikeString(_) => {
                kinds.push(Kind::String { can_be_empty: false, can_be_zero: false, is_numeric: false });
            }
        },
        TAtomic::Array(array) => {
            kinds.push(Kind::Array { can_be_empty: !array.is_non_empty(), can_be_filled: !array.is_empty() });
        }
        TAtomic::Iterable(_) => kinds.extend([Kind::ANY_ARRAY, Kind::Object(None)]),
        TAtomic::Object(object) => kinds.push(match object {
            TObject::Named(object) if object.intersection_types.is_none() => Kind::Object(Some(object.name)),
            TObject::Enum(r#enum) => Kind::Case(r#enum.name, r#enum.case),
            _ => Kind::Object(None),
        }),
        TAtomic::Mixed(mixed) => {
            if !mixed.is_non_null() && !mixed.is_truthy() {
                kinds.push(Kind::Null);
            }

            if mixed.is_truthy() {
                kinds.extend([
                    Kind::True,
                    Kind::Integer(i64::MIN, -1),
                    Kind::Integer(1, i64::MAX),
                    Kind::Float(None),
                    Kind::String { can_be_empty: false, can_be_zero: false, is_numeric: false },
                    Kind::Array { can_be_empty: false, can_be_filled: true },
                    Kind::Object(None),
                    Kind::Other,
                ]);
            } else if mixed.is_falsy() {
                kinds.extend([Kind::False, Kind::Integer(0, 0), Kind::Float(Some(0.0)), Kind::EMPTY_ARRAY]);
                kinds.extend([Kind::text(b""), Kind::text(b"0")]);
            } else {
                kinds.extend(ANY_NUMBER);
                kinds.extend(ANY_BOOLEAN);
                kinds.extend([Kind::ANY_STRING, Kind::ANY_ARRAY, Kind::Object(None), Kind::Other]);
            }
        }
        TAtomic::GenericParameter(parameter) => {
            for constraint in parameter.constraint.types.as_ref() {
                push_kinds(constraint, kinds)?;
            }
        }
        TAtomic::Resource(_) | TAtomic::Callable(_) => kinds.push(Kind::Other),
        TAtomic::Never => {}
        TAtomic::Reference(_)
        | TAtomic::Variable(_)
        | TAtomic::Conditional(_)
        | TAtomic::Derived(_)
        | TAtomic::Alias(_)
        | TAtomic::Placeholder => return None,
    }

    Some(())
}

fn convert_string(string: &TString) -> Kind {
    match string.get_known_literal_atom() {
        Some(text) => Kind::Text(text),
        None => Kind::String {
            can_be_empty: !string.is_non_empty && !string.is_truthy && !string.is_numeric,
            can_be_zero: !string.is_truthy,
            is_numeric: string.is_numeric,
        },
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(crate) mod tests {
    use std::borrow::Cow;
    use std::path::Path;
    use std::sync::Arc;

    use pretty_assertions::assert_eq;

    use mago_analyzer::plugin::PluginRegistry;
    use mago_analyzer::settings::Settings;
    use mago_database::Database;
    use mago_database::DatabaseConfiguration;
    use mago_mutator::mutated_file::generate_all_with_facts;
    use mago_mutator::registry::MutatorRegistry;
    use mago_php_version::PHPVersion;
    use mago_reporting::CompiledIgnoreSet;
    use mago_reporting::Level;
    use mago_span::Position;
    use mago_syntax::settings::ParserSettings;

    use crate::PRELUDE;
    use crate::issues::IssuePolicy;

    use super::*;

    /// Returns the original text and the replacement of each mutant in the first file.
    fn get_mutants(mutator: &'static str, files: &[&str]) -> Vec<String> {
        let version = PHPVersion::LATEST;
        let registry = MutatorRegistry::build(&[mutator].into());

        with_facts(version, files, |facts, file| {
            let settings = ParserSettings::default();
            let mutated_files = generate_all_with_facts(vec![file], &registry, version, settings, facts, || {});

            mutated_files
                .iter()
                .flat_map(|mutated_file| &mutated_file.result.mutants)
                .map(|mutant| {
                    let [original, replacement] =
                        [&mutant.original, &mutant.replacement].map(|text| String::from_utf8_lossy(text));

                    format!("{original} -> {replacement}")
                })
                .collect()
        })
    }

    /// Runs a function with the facts of a project and with its first file.
    pub(crate) fn with_facts<T>(
        version: PHPVersion,
        files: &[&str],
        run: impl FnOnce(&ProjectFacts<'_>, Arc<File>) -> T,
    ) -> T {
        with_project(version, files, |project, file| run(&ProjectFacts::new(project), file))
    }

    /// Runs a function with a project and with its first file.
    fn with_project<T>(
        version: PHPVersion,
        files: &[&str],
        run: impl FnOnce(&mut AnalyzedProject, Arc<File>) -> T,
    ) -> T {
        let configuration = DatabaseConfiguration::new(Path::new("/"), vec![], vec![], vec![], vec![]).into_static();
        let mut database = Database::new(configuration);
        let files: Vec<_> = files
            .iter()
            .enumerate()
            .map(|(number, code)| {
                let name = format!("{number}.php").into_bytes();

                database.add(File::ephemeral(Cow::Owned(name), Cow::Owned(format!("<?php {code}").into_bytes())))
            })
            .collect();

        let prelude = PRELUDE.clone();
        database.merge_base(prelude.database);

        let policy = IssuePolicy {
            minimum_fail_level: Level::Note,
            ignore_set: CompiledIgnoreSet::default(),
            baseline: None,
            parser_settings: ParserSettings::default(),
        };
        let analysis = FileAnalysis {
            registry: PluginRegistry::with_library_providers().into(),
            settings: Settings { version, ..Settings::default() },
            parser_settings: ParserSettings::default(),
        };
        let (project, types) = Project::with_types(
            analysis,
            policy,
            database.read_only(),
            prelude.metadata,
            HashMap::new(),
            &files[..1].iter().copied().collect(),
            true,
        )
        .unwrap();
        let files_to_read = database.read_only();
        let mut project = AnalyzedProject { project, types, other_scans: HashMap::new(), files: files_to_read };

        let file = database.get(&files[0]).unwrap();
        run(&mut project, file)
    }

    #[test]
    fn facts_know_the_parameters_of_php() {
        let code = "function f($a, $b): void { g(trim($a), trim(characters: $a, string: $b), strlen($a)); }";

        assert_eq!(
            get_mutants("unwrap-call", &[code]),
            ["trim($a) -> $a", "trim(characters: $a, string: $b) -> $a", "trim(characters: $a, string: $b) -> $b"]
        );
    }

    #[test]
    fn facts_ignore_files_with_the_same_names() {
        let code = "class A { protected function b(): void {} }";

        assert!(get_mutants("reduce-visibility", &[code]).is_empty());
        assert_eq!(get_mutants("reduce-visibility", &[code, "class A {}"]), ["protected -> private"]);
    }

    #[test]
    fn facts_know_the_types_of_operands() {
        let code = "function f(?DateTime $a, DateTime $b): array { return [$a?->format('y'), $b?->format('y')]; }";

        assert_eq!(get_mutants("remove-null-safe", &[code]), ["?-> -> ->"]);
    }

    #[test]
    fn facts_know_the_ranges_of_numbers() {
        let code = "/** @param int<1, max> $a */ function f(int $a): int { return $a; }";

        with_facts(PHPVersion::LATEST, &[code], |facts, file| {
            let start = String::from_utf8_lossy(&file.contents).rfind("$a").unwrap() as u32;
            let span = Span::new(file.id, Position::new(start), Position::new(start + 2));

            assert_eq!(facts.get_type(span), Some(Type::new(vec![Kind::Integer(1, i64::MAX)])));
        });
    }

    #[test]
    fn facts_know_the_parents_of_other_files() {
        let files = [
            "namespace A; try { f(); } catch (Base | Child $e) {}",
            "namespace A; class Base extends \\Exception {} class Child extends Base {}",
        ];

        assert_eq!(get_mutants("remove-catch-type", &files), ["Base |  -> "]);
        assert_eq!(get_mutants("remove-catch-type", &files[..1]).len(), 2);
    }

    #[test]
    fn facts_know_the_child_classes_of_other_files() {
        let code = "namespace A; class B { protected function c(): void {} }";

        assert_eq!(
            get_mutants("reduce-visibility", &[code, "namespace A; class D extends B {}"]),
            ["protected -> private"]
        );
    }

    #[test]
    fn facts_know_that_a_truthy_value_can_be_a_float_or_a_resource() {
        let code = "function a(mixed $a): void { if ($a) { b($a); } }";

        with_facts(PHPVersion::LATEST, &[code], |facts, file| {
            let start = String::from_utf8_lossy(&file.contents).rfind("$a").unwrap() as u32;
            let span = Span::new(file.id, Position::new(start), Position::new(start + 2));
            let r#type = facts.get_type(span).unwrap();

            for (kind, expected) in [
                (Kind::Float(Some(1.5)), true),
                (Kind::Other, true),
                (Kind::Integer(1, 1), true),
                (Kind::Integer(0, 0), false),
                (Kind::False, false),
                (Kind::Null, false),
            ] {
                assert_eq!(r#type.accepts(kind), expected, "{kind:?}");
            }
        });
    }

    #[test]
    fn facts_know_the_files_that_only_declare() {
        let class = "namespace A; class B {}";

        let plain: &[&[&str]] = &[
            &[class],
            &[class, class],
            &["declare(strict_types=1); namespace A; use D\\E; final class b {} ?>"],
            &[
                "namespace A { enum B: string implements C { const E = F::G; case D = 'd'; } } namespace D { use E\\F; }",
                "namespace A; #[E(f())] interface C { function c(?int $a = null, int|null $b = null, $c = null, ...$d): void; }",
            ],
            &[
                "namespace A; class B extends C implements \\Countable { use D; }",
                "namespace A; class C {}",
                "namespace A; trait D {}",
            ],
            &["namespace A; class B { function c(): object { return new class extends D {}; } }"],
            &[
                "namespace A; class B extends C {}",
                "namespace A; \\class_exists(D::class); class C {}",
                "namespace A; class_exists(C::class); class D {}",
            ],
        ];

        let others: &[&[&str]] = &[
            &[],
            &["namespace A; class C {}"],
            &["namespace A; class B {} class C {}"],
            &["namespace A; class C { function d(): void { class B {} } }"],
            &["namespace A; class B {} function c(): void {}"],
            &["namespace A; class B {} const C = 1;"],
            &["namespace A; class B { function c(int $a = null) {} }"],
            &["namespace A; class B { function c($a = 1, $b) {} }"],
            &["namespace A; class B implements \\Countable { function count() { return 1; } }"],
            &[
                "namespace A; class B extends C implements \\SeekableIterator {}",
                "namespace A; class C { function next() {} }",
            ],
            &["namespace A; class B { use C; }", "namespace A; #[\\Deprecated] trait C {}"],
            &["namespace A; class B extends C {}", "namespace A; class C {} class D {}"],
            &[
                "namespace A; class B extends C {}",
                "namespace A; class_exists(D::class); class C {}",
                "namespace A; class D {} class E {}",
            ],
            &["namespace A; class B {} \\class_alias(B::class, 'A\\C');"],
            &["namespace A; class C {} \\class_alias(C::class, 'A\\B');"],
            &["namespace A; if (true) { class B {} }"],
            &["namespace A; require 'c.php'; class B {}"],
            &["namespace A; class B {} f();"],
            &["namespace A; class B {} $a = 1;"],
            &["namespace A; class B {} return 1;"],
            &["namespace A; class B {} ?> a"],
            &["namespace A { class B {} } namespace { f(); }"],
            &["namespace A; class_exists(C::class); class B {}", "namespace A; class C {}"],
            &["namespace A; class B { function }"],
            &[class, "namespace A; final class B {}"],
            &[class, "namespace A; if (false) { class B {} }"],
            &[class, "\\class_alias('A\\C', 'A\\B');"],
            &["namespace A; class B extends C {}"],
            &["namespace A; class B extends C {}", "namespace A; class C {} f();"],
            &["namespace A; class B implements C {}", "namespace A; interface C {} f();"],
            &["namespace A; class B { use C; }", "namespace A; trait C {} f();"],
            &["namespace A; class B extends C {}", "namespace A; class_exists(D::class); class C {}"],
            &[
                "namespace A; class B extends C {}",
                "namespace A; class_exists(D::class, f()); class C {}",
                "namespace A; class D {}",
            ],
        ];

        let cases = || plain.iter().chain(others).enumerate();
        let codes: Vec<_> = cases()
            .flat_map(|(index, files)| {
                files.iter().map(move |code| {
                    code.replace("namespace A", &format!("namespace A{index}")).replace("'A\\", &format!("'A{index}\\"))
                })
            })
            .collect();
        let codes: Vec<_> = codes.iter().map(String::as_str).collect();

        with_facts(PHPVersion::LATEST, &codes, |facts, _| {
            for (index, files) in cases() {
                let class = format!("A{index}\\B");

                assert_eq!(facts.loads_only_declarations(class.as_bytes()), index < plain.len(), "{files:?}");
            }
        });

        assert!(get_mutants("remove-call", &["namespace A; class_exists(B::class);", class]).is_empty());

        assert_eq!(get_mutants("remove-call", &["class_exists(\\DateTime::class);"]).len(), 1);
    }

    #[test]
    fn facts_need_the_file_of_a_class() {
        let files = ["class_exists(A::class);", "class A {}"];
        let is_known = |change: fn(&mut AnalyzedProject)| {
            with_project(PHPVersion::LATEST, &files, |project, _| {
                change(project);

                ProjectFacts::new(project).loads_only_declarations(b"A")
            })
        };

        assert!(is_known(|_| {}));
        assert!(!is_known(|project| project.files = ReadDatabase::empty()));
        assert!(!is_known(|project| {
            let name = ascii_lowercase_word(b"A");
            let scan = project.project.scans.iter().find(|scan| scan.class_likes.contains_key(&name)).unwrap().clone();

            project.other_scans.insert(FileId::zero(), scan);
        }));
    }
}
