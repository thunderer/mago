use rayon::iter::IntoParallelIterator;
use rayon::iter::IntoParallelRefIterator;
use rayon::iter::ParallelIterator;
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::OnceLock;

use mago_allocator::LocalArena;
use mago_analyzer::Analyzer;
use mago_analyzer::analysis_result::AnalysisResult;
use mago_analyzer::artifacts::AnalysisArtifacts;
use mago_analyzer::plugin::PluginRegistry;
use mago_analyzer::replay::FunctionAnalyses;
use mago_analyzer::replay::SourceEdit;
use mago_analyzer::settings::Settings;
use mago_codex::metadata::CodebaseMetadata;
use mago_codex::populator::populate_codebase;
use mago_codex::populator::populate_codebase_parallel_without_references;
use mago_codex::reference::SymbolReferences;
use mago_database::Database;
use mago_database::DatabaseReader;
use mago_database::ReadDatabase;
use mago_database::file::File;
use mago_database::file::FileId;
use mago_database::file::FileType;
use mago_mutator::mutant::Mutant;
use mago_mutator::mutated_file::MutatedFile;
use mago_names::ResolvedNames;
use mago_names::resolver::NameResolver;
use mago_orchestrator::Orchestrator;
use mago_orchestrator::OrchestratorError;
use mago_reporting::CompiledIgnoreSet;
use mago_reporting::Issue;
use mago_reporting::IssueCollection;
use mago_syntax::cst::Program;
use mago_syntax::parser::parse_file_with_settings;
use mago_syntax::settings::ParserSettings;
use mago_word::Word;
use mago_word::WordSet;

use crate::facts::AnalyzedProject;
use crate::facts::ExpressionTypes;
use crate::facts::collect_types;
use crate::hierarchy::ProjectScan;
use crate::host::JudgeSettings;
use crate::host::ProjectHost;
use crate::impact::ChangedSymbols;
use crate::impact::IdentifierIndex;
use crate::impact::Impact;
use crate::impact::TraitAliases;
use crate::impact::collect_names;
use crate::impact::has_same_types;
use crate::impact::is_synthetic;
use crate::issues::FailingIssues;
use crate::issues::FileVersion;
use crate::issues::IssuePolicy;
use crate::issues::MutatedRange;
use crate::issues::collect_unsuppressed;
use crate::judge::Job;
use crate::judge::Verdict;
use crate::judge::create_jobs;
use crate::judge::run_jobs;
use crate::judge::scan_file;
use crate::pragma;
use crate::swap::Swap;
use crate::swap::get_descendants;

/// The scanned project, which every thread shares.
pub(crate) struct Project {
    pub(crate) analysis: FileAnalysis,
    policy: IssuePolicy,
    database: ReadDatabase,
    host_files: Vec<Arc<File>>,
    identifiers: OnceLock<IdentifierIndex>,
    /// The names that the expressions of each host file give as a text.
    texts: Vec<HashSet<Box<[u8]>>>,
    trait_aliases: OnceLock<TraitAliases>,
    pub(crate) builtin: CodebaseMetadata,
    pub(crate) scans: Vec<CodebaseMetadata>,
    pub(crate) scan_positions: HashMap<FileId, usize>,
    /// The files with the name of a declaration that another file, a patch, or PHP itself also has.
    pub(crate) contested_files: HashSet<FileId>,
    /// The files with a declaration that another file, a patch, or PHP itself also has with the same kind.
    ///
    /// A class alias with the name of a class is not in this set: the two have no common entry in the codebase.
    conflicting_files: HashSet<FileId>,
    /// All scans in one codebase, before its inheritance is resolved.
    merged: CodebaseMetadata,
    pub(crate) codebase: CodebaseMetadata,
    /// The analyses of the functions of each mutated file.
    functions: HashMap<FileId, FunctionAnalyses>,
    original: FailingIssues,
    /// The issues of each mutated file without the effect of its pragmas, from the first mutant that needs them.
    original_unsuppressed: HashMap<FileId, OnceLock<Arc<FailingIssues>>>,
}

pub(crate) struct FileAnalysis {
    pub(crate) registry: Arc<PluginRegistry>,
    pub(crate) settings: Settings,
    pub(crate) parser_settings: ParserSettings,
}

/// What an analysis of a file does with the analyses of its functions.
enum FunctionReuse<'project> {
    None,
    Capture(&'project RefCell<FunctionAnalyses>),
    Replay(&'project FunctionAnalyses, SourceEdit),
}

/// The state of one thread: a codebase that takes the declarations of one mutant at a time.
struct Worker<'project> {
    project: &'project Project,
    codebase: Option<CodebaseMetadata>,
}

/// Analyzes the mutated files, and every other file that a mutant can affect.
///
/// The analysis of the project without mutants comes from `analyzed`, if it is there.
pub(crate) fn judge(
    host: &dyn ProjectHost,
    settings: &JudgeSettings<'_>,
    mutated_files: &[MutatedFile],
    scan: Option<ProjectScan>,
    analyzed: Option<AnalyzedProject>,
) -> Result<Vec<Verdict>, OrchestratorError> {
    if let Some(AnalyzedProject { project, .. }) = analyzed {
        let host_files: HashSet<_> = project.host_files.iter().map(|file| file.id).collect();
        let jobs = create_jobs(mutated_files, |file_id| host_files.contains(&file_id));
        if jobs.is_empty() {
            return Ok(Vec::new());
        }

        return judge_with_shared_project(&project, &jobs);
    }

    let mut orchestrator = host.create_orchestrator();
    orchestrator.add_exclude_patterns(settings.analyzer.excludes.iter());

    let external_analyzer = host.start_external_analyzer();
    let has_external_analyzer = external_analyzer.is_some();
    if let Some(external_analyzer) = external_analyzer {
        orchestrator.set_external_analyzer_handle(external_analyzer);
    }

    let mut database = orchestrator.load_database(settings.workspace, true, None, None)?;
    let host_files: HashSet<_> =
        database.files().filter(|file| file.file_type == FileType::Host).map(|file| file.id).collect();
    let jobs = create_jobs(mutated_files, |file_id| host_files.contains(&file_id));
    if jobs.is_empty() {
        return Ok(Vec::new());
    }

    let (prelude, scans) =
        scan.map_or_else(|| (host.load_prelude(), HashMap::new()), |scan| (scan.prelude, scan.files));
    database.merge_base(prelude.database);

    let policy = create_policy(host, settings, orchestrator.config.parser_settings);

    if has_external_analyzer {
        tracing::warn!("The analyzer extensions see the whole project, so the analyzer runs once for each mutant.");

        judge_with_full_runs(&orchestrator, database, &prelude.metadata, &prelude.symbol_references, &policy, &jobs)
    } else {
        let analysis = FileAnalysis::new(&orchestrator);

        let mutated_file_ids = jobs.iter().map(|job| job.file.id).collect();
        let project = Project::new(analysis, policy, database.read_only(), prelude.metadata, scans, &mutated_file_ids)?;

        judge_with_shared_project(&project, &jobs)
    }
}

pub(crate) fn create_policy(
    host: &dyn ProjectHost,
    settings: &JudgeSettings<'_>,
    parser_settings: ParserSettings,
) -> IssuePolicy {
    IssuePolicy {
        minimum_fail_level: settings.analyzer.minimum_fail_level,
        ignore_set: CompiledIgnoreSet::compile(settings.analyzer.ignore, settings.glob),
        baseline: host.read_baseline(),
        parser_settings,
    }
}

fn judge_with_shared_project(project: &Project, jobs: &[Job<'_>]) -> Result<Vec<Verdict>, OrchestratorError> {
    run_jobs(
        jobs,
        "🔬 Analyzing mutants",
        || (LocalArena::new(), Worker { project, codebase: None }),
        |(arena, worker), job, verdicts| {
            for &(mutant_index, mutant) in &job.mutants {
                let mutated = Arc::new(pragma::apply(mutant, job.file, project.analysis.parser_settings));
                if let Some(code) = worker.judge(arena, &mutated, mutant)? {
                    verdicts.push(Verdict { file_index: job.file_index, mutant_index, code });
                }

                arena.reset();
            }

            Ok(())
        },
    )
}

/// Runs the whole analysis for each mutant, as the `analyze` command does.
fn judge_with_full_runs(
    orchestrator: &Orchestrator<'_>,
    mut database: Database<'_>,
    metadata: &CodebaseMetadata,
    symbol_references: &SymbolReferences,
    policy: &IssuePolicy,
    jobs: &[Job<'_>],
) -> Result<Vec<Verdict>, OrchestratorError> {
    let analyze = |database: ReadDatabase| {
        orchestrator.get_analysis_service(database, metadata.clone(), symbol_references.clone()).run_issues()
    };

    let original_database = database.read_only();
    let original =
        policy.collect(analyze(database.read_only())?.iter(), |file_id| original_database.get(&file_id).ok());

    let mut verdicts = Vec::new();
    for job in jobs {
        let original_unsuppressed = OnceLock::new();
        for &(mutant_index, mutant) in &job.mutants {
            let mutated = pragma::apply(mutant, job.file, orchestrator.config.parser_settings);
            database.update(job.file.id, mutated.contents.clone());

            let mutated_database = database.read_only();
            let get_file = |file_id: FileId| mutated_database.get(&file_id).ok();
            let issues = analyze(database.read_only())?;
            let code = policy.get_kill(&original, issues, &MutatedRange::new(mutant), get_file, |version| {
                collect_unsuppressed(version, job.file, &mutated, &original_unsuppressed, |file| {
                    database.update(file.id, file.contents.clone());

                    Ok(policy.collect(analyze(database.read_only())?.iter(), get_file))
                })
            })?;
            if let Some(code) = code {
                verdicts.push(Verdict { file_index: job.file_index, mutant_index, code });
            }
        }

        database.update(job.file.id, Cow::Owned(job.file.contents.to_vec()));
    }

    Ok(verdicts)
}

impl Project {
    fn new(
        analysis: FileAnalysis,
        policy: IssuePolicy,
        database: ReadDatabase,
        builtin: CodebaseMetadata,
        known_scans: HashMap<FileId, CodebaseMetadata>,
        mutated_files: &HashSet<FileId>,
    ) -> Result<Self, OrchestratorError> {
        Self::with_types(analysis, policy, database, builtin, known_scans, mutated_files, false)
            .map(|(project, _)| project)
    }

    /// Analyzes the project. If `keeps_types` is true, this also returns the types of the expressions of each mutated file.
    pub(crate) fn with_types(
        analysis: FileAnalysis,
        policy: IssuePolicy,
        database: ReadDatabase,
        builtin: CodebaseMetadata,
        mut known_scans: HashMap<FileId, CodebaseMetadata>,
        mutated_files: &HashSet<FileId>,
        keeps_types: bool,
    ) -> Result<(Self, HashMap<FileId, ExpressionTypes>), OrchestratorError> {
        let source_files: Vec<_> = database.files().filter(|file| file.file_type != FileType::Builtin).collect();
        let host_files: Vec<_> =
            source_files.iter().filter(|file| file.file_type == FileType::Host).map(Arc::clone).collect();

        let known_scans: Vec<_> = source_files.iter().map(|file| (file, known_scans.remove(&file.id))).collect();
        let scans: Vec<_> = known_scans
            .into_par_iter()
            .map_init(LocalArena::new, |arena, (file, scan)| {
                scan.unwrap_or_else(|| {
                    let (_, _, scan) = analysis.scan(arena, file);
                    arena.reset();

                    scan
                })
            })
            .collect();

        let merged = merge(&builtin, &scans);
        let mut codebase = merged.clone();
        populate_codebase_parallel_without_references(&mut codebase, WordSet::default(), foldhash::HashSet::default());

        let results = host_files
            .par_iter()
            .map_init(LocalArena::new, |arena, file| {
                let program = parse_file_with_settings(arena, file, analysis.parser_settings);
                let resolved_names = NameResolver::new(arena).resolve(program);
                let is_mutated = mutated_files.contains(&file.id);
                let functions = RefCell::new(FunctionAnalyses::default());
                let reuse = if is_mutated { FunctionReuse::Capture(&functions) } else { FunctionReuse::None };
                let result = analysis
                    .analyze_with_artifacts(arena, file, program, &resolved_names, &codebase, reuse)
                    .map(|(issues, artifacts)| {
                        let types = (keeps_types && is_mutated).then(|| (file.id, collect_types(&artifacts)));

                        (issues, types, collect_names(artifacts.expression_types.values().map(AsRef::as_ref)))
                    });
                arena.reset();

                result.map(|(issues, types, texts)| (((issues, types), texts), (file.id, functions.into_inner())))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let (results, functions): (Vec<_>, HashMap<_, _>) = results.into_iter().unzip();
        let (results, texts): (Vec<_>, Vec<_>) = results.into_iter().unzip();
        let (issues, types): (Vec<_>, Vec<_>) = results.into_iter().unzip();
        let codebase_issues = codebase.take_issues(true);

        let original = policy
            .collect(issues.iter().chain([&codebase_issues]).flat_map(IssueCollection::iter), |file_id| {
                database.get(&file_id).ok()
            });

        let (contested_files, conflicting_files) = find_contested_files(&builtin, &source_files, &scans);
        let project = Self {
            contested_files,
            conflicting_files,
            scan_positions: source_files.iter().enumerate().map(|(position, file)| (file.id, position)).collect(),
            identifiers: OnceLock::new(),
            texts,
            trait_aliases: OnceLock::new(),
            analysis,
            policy,
            database,
            host_files,
            builtin,
            scans,
            merged,
            codebase,
            original,
            original_unsuppressed: mutated_files.iter().map(|&file_id| (file_id, OnceLock::new())).collect(),
            functions,
        };

        Ok((project, types.into_iter().flatten().collect()))
    }

    fn scan_of(&self, file_id: FileId) -> &CodebaseMetadata {
        &self.scans[self.scan_positions[&file_id]]
    }

    /// Returns the analyses of the functions that a mutant does not touch, if only one function is different.
    ///
    /// The mutant needs an impact on its file only: no function reads a fact that is different in another one.
    fn get_replay(&self, mutant: &Mutant) -> FunctionReuse<'_> {
        let edit = SourceEdit::new(mutant.span.start.offset, &mutant.original, &mutant.replacement);
        let changes_anonymous_class = self.scan_of(mutant.file_id).class_likes.iter().any(|(&name, metadata)| {
            is_synthetic(name) && metadata.span.start < mutant.span.end && mutant.span.start < metadata.span.end
        });

        match (self.functions.get(&mutant.file_id), self.database.get(&mutant.file_id)) {
            (Some(functions), Ok(file)) if !changes_anonymous_class && functions.contain(&edit, &file.contents) => {
                FunctionReuse::Replay(functions, edit)
            }
            _ => FunctionReuse::None,
        }
    }

    /// Whether the declarations of a mutant can go into the populated codebase, with the result of a new build.
    fn can_swap(&self, file_id: FileId, scan: &CodebaseMetadata, impact: &Impact) -> bool {
        let has_patches = !self.merged.patch_class_likes.is_empty()
            || !self.merged.patch_function_likes.is_empty()
            || !self.merged.patch_constants.is_empty();

        let needs_merge = self.conflicting_files.contains(&file_id) || (has_patches && *impact == Impact::Project);

        !needs_merge && has_same_types(self.scan_of(file_id), scan)
    }

    /// Builds the codebase of a mutant from the scans, as a run on the mutated project does.
    fn build_codebase(&self, file_id: FileId, scan: CodebaseMetadata, impact: &Impact) -> CodebaseMetadata {
        let position = self.scan_positions[&file_id];
        let mut codebase = if *impact == Impact::Project || self.contested_files.contains(&file_id) {
            merge(&self.builtin, self.scans[..position].iter().chain([&scan]).chain(&self.scans[position + 1..]))
        } else {
            let mut codebase = self.merged.clone();
            codebase.remove_entries_by_keys(&self.scans[position].extract_owned_keys(&self.merged));
            codebase.extend(scan);

            codebase
        };

        populate_codebase(
            &mut codebase,
            &mut SymbolReferences::new(),
            WordSet::default(),
            foldhash::HashSet::default(),
        );

        codebase
    }

    /// Returns the files, apart from the mutated one, whose analysis can change.
    fn get_affected_files(&self, file_id: FileId, impact: &Impact) -> Vec<&Arc<File>> {
        let mut files: Vec<_> = match impact {
            Impact::File => return Vec::new(),
            Impact::Project => self.host_files.iter().collect(),
            Impact::Symbols(symbols) => self.get_files_with(symbols),
        };

        files.retain(|file| file.id != file_id);
        files
    }

    fn get_files_with(&self, symbols: &ChangedSymbols) -> Vec<&Arc<File>> {
        let aliases = self.trait_aliases.get_or_init(|| TraitAliases::new(&self.codebase));
        let mut names = symbols.names.clone();
        if !aliases.extend(&mut names) {
            return self.host_files.iter().collect();
        }

        let identifiers = self.identifiers.get_or_init(|| IdentifierIndex::new(&self.host_files, &self.texts));
        let mut positions: BTreeSet<usize> = names.iter().flat_map(|name| identifiers.get(name)).copied().collect();

        let descendants = get_descendants(&self.codebase, symbols.class_likes.iter().copied());

        let descendant_files: HashSet<FileId> = descendants
            .iter()
            .filter_map(|name| self.codebase.class_likes.get(name))
            .map(|metadata| metadata.span.file_id)
            .collect();
        positions.extend(
            self.host_files
                .iter()
                .enumerate()
                .filter(|(_, file)| descendant_files.contains(&file.id))
                .map(|(position, _)| position),
        );

        positions.into_iter().map(|position| &self.host_files[position]).collect()
    }
}

impl Worker<'_> {
    fn judge(
        &mut self,
        arena: &LocalArena,
        mutated: &Arc<File>,
        mutant: &Mutant,
    ) -> Result<Option<String>, OrchestratorError> {
        let project = self.project;
        let analysis = &project.analysis;
        let (program, resolved_names, scan) = analysis.scan(arena, mutated);
        let original = project.scan_of(mutated.id);
        let impact = Impact::between(original, &scan, &project.codebase);

        let can_swap = project.can_swap(mutated.id, &scan, &impact);
        let reuse = if can_swap && impact == Impact::File { project.get_replay(mutant) } else { FunctionReuse::None };

        let analyze = |codebase: &CodebaseMetadata| {
            let mut issues = analysis.analyze(arena, mutated, program, &resolved_names, codebase, reuse)?;
            for file in project.get_affected_files(mutated.id, &impact) {
                let program = parse_file_with_settings(arena, file, analysis.parser_settings);
                let resolved_names = NameResolver::new(arena).resolve(program);

                issues.extend(analysis.analyze(
                    arena,
                    file,
                    program,
                    &resolved_names,
                    codebase,
                    FunctionReuse::None,
                )?);
            }

            Ok::<_, OrchestratorError>(issues)
        };

        let get_kill = |issues, codebase: &CodebaseMetadata| {
            let original_file = project.database.get(&mutated.id)?;
            let get_file = |file_id| {
                if file_id == mutated.id { Some(Arc::clone(mutated)) } else { project.database.get(&file_id).ok() }
            };

            project.policy.get_kill(&project.original, issues, &MutatedRange::new(mutant), get_file, |version| {
                let known_original = &project.original_unsuppressed[&mutated.id];
                let codebase = if version == FileVersion::Original { &project.codebase } else { codebase };

                collect_unsuppressed(version, &original_file, mutated, known_original, |file| {
                    let arena = LocalArena::new();
                    let program = parse_file_with_settings(&arena, file, analysis.parser_settings);
                    let resolved_names = NameResolver::new(&arena).resolve(program);
                    let issues =
                        analysis.analyze(&arena, file, program, &resolved_names, codebase, FunctionReuse::None)?;

                    Ok(project.policy.collect(issues.iter(), get_file))
                })
            })
        };

        if can_swap {
            let codebase = self.codebase.get_or_insert_with(|| project.codebase.clone());
            let mut swap = Swap::new(codebase, &project.merged, original, scan);
            let codebase_issues = swap.take_issues();
            let mut issues = analyze(&swap)?;
            issues.extend(codebase_issues);

            get_kill(issues, &swap)
        } else {
            let mut codebase = project.build_codebase(mutated.id, scan, &impact);
            let mut issues = analyze(&codebase)?;
            issues.extend(codebase.take_issues(true));

            get_kill(issues, &codebase)
        }
    }
}

impl FileAnalysis {
    pub(crate) fn new(orchestrator: &Orchestrator<'_>) -> Self {
        Self {
            registry: orchestrator.get_analyzer_plugin_registry(),
            settings: orchestrator.config.analyzer_settings.clone(),
            parser_settings: orchestrator.config.parser_settings,
        }
    }

    fn scan<'arena>(
        &self,
        arena: &'arena LocalArena,
        file: &File,
    ) -> (&'arena Program<'arena>, ResolvedNames<'arena>, CodebaseMetadata) {
        scan_file(arena, file, self.parser_settings, self.settings.version)
    }

    /// Analyzes a file as [`Self::analyze`] does, and returns the types of all its expressions too.
    fn analyze_with_artifacts<'arena>(
        &self,
        arena: &'arena LocalArena,
        file: &File,
        program: &Program<'arena>,
        resolved_names: &ResolvedNames<'arena>,
        codebase: &CodebaseMetadata,
        reuse: FunctionReuse<'_>,
    ) -> Result<(IssueCollection, AnalysisArtifacts), OrchestratorError> {
        let mut result = create_result(program);
        let artifacts = self
            .create_analyzer(arena, file, resolved_names, codebase, reuse)
            .analyze_with_artifacts(program, &mut result)?;

        Ok((result.issues, artifacts))
    }

    fn analyze<'arena>(
        &self,
        arena: &'arena LocalArena,
        file: &File,
        program: &Program<'arena>,
        resolved_names: &ResolvedNames<'arena>,
        codebase: &CodebaseMetadata,
        reuse: FunctionReuse<'_>,
    ) -> Result<IssueCollection, OrchestratorError> {
        let mut result = create_result(program);
        self.create_analyzer(arena, file, resolved_names, codebase, reuse).analyze(program, &mut result)?;

        Ok(result.issues)
    }

    fn create_analyzer<'ctx, 'ast, 'arena>(
        &'ctx self,
        arena: &'arena LocalArena,
        file: &'ctx File,
        resolved_names: &'ast ResolvedNames<'arena>,
        codebase: &'ctx CodebaseMetadata,
        reuse: FunctionReuse<'ctx>,
    ) -> Analyzer<'ctx, 'ast, 'arena, LocalArena> {
        let analyzer = Analyzer::new(arena, file, resolved_names, codebase, &self.registry, self.settings.clone());

        match reuse {
            FunctionReuse::None => analyzer,
            FunctionReuse::Capture(functions) => analyzer.with_function_capture(functions),
            FunctionReuse::Replay(functions, edit) => analyzer.with_function_replay(functions, edit),
        }
    }
}

/// Creates the result of an analysis with the parse errors of the program.
fn create_result(program: &Program<'_>) -> AnalysisResult {
    let mut result = AnalysisResult::new(SymbolReferences::new());
    result.issues.extend(program.errors.iter().map(Issue::from));

    result
}

fn merge<'scan>(
    builtin: &CodebaseMetadata,
    scans: impl IntoIterator<Item = &'scan CodebaseMetadata>,
) -> CodebaseMetadata {
    let mut codebase = builtin.clone();
    for scan in scans {
        codebase.extend_ref(scan);
    }

    codebase.apply_patches_pass();
    codebase
}

/// Returns the files with a name that another one also declares, and the ones where the declarations have the same kind.
fn find_contested_files(
    builtin: &CodebaseMetadata,
    files: &[Arc<File>],
    scans: &[CodebaseMetadata],
) -> (HashSet<FileId>, HashSet<FileId>) {
    #[derive(Eq, PartialEq, Hash)]
    enum Declaration {
        ClassLike(Word),
        ClassLikeAlias(Word),
        FunctionLike(Word, Word),
        Constant(Word),
    }

    let get_declarations = |codebase: &CodebaseMetadata| -> HashSet<Declaration> {
        let class_likes = codebase.class_likes.keys().chain(codebase.patch_class_likes.keys());
        let aliases = codebase.class_like_alias_declarations().map(|(alias, _, _)| Declaration::ClassLikeAlias(alias));
        let function_likes = codebase.function_likes.keys().chain(codebase.patch_function_likes.keys());
        let constants = codebase.constants.keys().chain(codebase.patch_constants.keys());

        class_likes
            .copied()
            .map(Declaration::ClassLike)
            .chain(aliases)
            .chain(function_likes.map(|&(scope, name)| Declaration::FunctionLike(scope, name)))
            .chain(constants.map(|&name| Declaration::Constant(name)))
            .collect()
    };

    let mut owners: HashMap<Declaration, Option<FileId>> =
        get_declarations(builtin).into_iter().map(|declaration| (declaration, None)).collect();
    let mut conflicting_files = HashSet::new();
    for (file, scan) in files.iter().zip(scans) {
        for declaration in get_declarations(scan) {
            if let Some(owner) = owners.get(&declaration) {
                conflicting_files.extend(*owner);
                conflicting_files.insert(file.id);
            } else {
                owners.insert(declaration, Some(file.id));
            }
        }
    }

    let mut contested_files = conflicting_files.clone();
    for (declaration, &file_id) in &owners {
        if let Declaration::ClassLikeAlias(name) = declaration
            && let Some(&class_file_id) = owners.get(&Declaration::ClassLike(*name))
            && class_file_id != file_id
        {
            contested_files.extend(file_id.into_iter().chain(class_file_id));
        }
    }

    (contested_files, conflicting_files)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::Path;

    use pretty_assertions::assert_eq;

    use mago_database::GlobSettings;
    use mago_formatter::settings::FormatSettings;
    use mago_mutator::mutated_file::generate_all;
    use mago_mutator::registry::MutatorRegistry;
    use mago_orchestrator::OrchestratorConfiguration;
    use mago_php_version::PHPVersion;
    use mago_reporting::Level;

    use crate::PRELUDE;

    use super::*;

    /// The name and the contents of a file.
    type Source = (&'static str, &'static str);

    /// The mutator, the line, and the code of the kill of a mutant, for the file and the number of the mutant.
    type Kills = BTreeMap<(String, usize), (String, String, String)>;

    const FILES: &[(&str, &str)] = &[
        (
            "functions.php",
            indoc::indoc! {r#"
                <?php

                namespace App;

                function is_text(int|string $value): bool
                {
                    return !\is_int($value);
                }

                function register(string $name = ''): void
                {
                    if ($name === '') {
                        return;
                    }

                    \define('App\LIMIT', 1 + 2);
                }

                function visitor(): Shape
                {
                    return new class extends Shape {
                        public function area(): int
                        {
                            return 1 + 1;
                        }
                    };
                }
            "#},
        ),
        (
            "text.php",
            indoc::indoc! {r#"
                <?php

                namespace App;

                function length(int|string $value): int
                {
                    if (is_text($value)) {
                        return \strlen($value);
                    }

                    return LIMIT > 0 ? 0 : -1;
                }

                $callback = static fn(int $value): int => $value + 1;
                register((string) $callback(1));
            "#},
        ),
        (
            "Shape.php",
            indoc::indoc! {"
                <?php

                namespace App;

                abstract class Shape
                {
                    protected int $size;

                    public function __construct(int $size = 1)
                    {
                        $this->size = $size;
                    }

                    abstract public function area(): int;

                    public function describe(): string
                    {
                        $this->prepare();

                        return 'area ' . $this->area();
                    }

                    protected function prepare(): void
                    {
                        $this->size++;
                    }

                    protected function scale(int $factor): int
                    {
                        return $this->size * $factor;
                    }
                }
            "},
        ),
        (
            "Square.php",
            indoc::indoc! {"
                <?php

                namespace App;

                final class Square extends Shape implements Describable
                {
                    use Counts;

                    private int $count = 0;

                    public function area(): int
                    {
                        return $this->scale($this->size) + $this->count;
                    }

                    protected function prepare(): void
                    {
                        parent::prepare();
                        $this->hit();
                    }

                    private function reset(): void
                    {
                        $this->count = 0;
                    }
                }
            "},
        ),
        (
            "Counts.php",
            indoc::indoc! {"
                <?php

                namespace App;

                interface Describable
                {
                    public function describe(): string;
                }

                trait Counts
                {
                    protected function hit(): void
                    {
                        $this->count++;
                        if (method_exists($this, 'reset')) {
                            $this->reset();
                        }
                    }
                }
            "},
        ),
        (
            "main.php",
            indoc::indoc! {"
                <?php

                namespace App;

                $square = new Square(2);
                echo $square->describe(), $square->area(), visitor()->describe(), length('text');
            "},
        ),
        (
            "Repository.php",
            indoc::indoc! {"
                <?php

                namespace App;

                /**
                 * @template T
                 */
                abstract class Repository
                {
                    private const int LIMIT = 10 + 5;

                    public function __construct(protected int $limit = self::LIMIT)
                    {
                    }

                    public function first(): ?object
                    {
                        $rows = $this->rows(1 + 1);

                        return $rows[0] ?? null;
                    }

                    /**
                     * @return list<T>
                     */
                    abstract protected function rows(int $limit): array;

                    /**
                     * @param list<T> $rows
                     *
                     * @return array<int, T>
                     */
                    protected function index(array $rows): array
                    {
                        if ($rows === [] && $this->limit > 1) {
                            throw new \\LogicException('empty');
                        }

                        return $rows;
                    }

                    protected function visit(): object
                    {
                        $visitor = new class extends Shape {
                            public function area(): int
                            {
                                return 2 * 3;
                            }
                        };

                        return $visitor;
                    }
                }
            "},
        ),
        (
            "ShapeRepository.php",
            indoc::indoc! {"
                <?php

                namespace App;

                /**
                 * @extends Repository<Shape>
                 */
                class ShapeRepository extends Repository
                {
                    private readonly string $name;

                    public function __construct(string $name, int $limit = 5)
                    {
                        parent::__construct($limit + 1);

                        $this->name = $name . '!';
                    }

                    public function name(): string
                    {
                        return $this->name;
                    }

                    protected function rows(int $limit): array
                    {
                        // @mago-expect analysis:non-existent-function
                        missing($limit + 1);

                        return $this->index([visitor(), new Square($limit)]);
                    }

                    protected function index(array $rows): array
                    {
                        return $limit = \\array_values($rows);
                    }
                }

                class_alias(ShapeRepository::class, 'App\\Shapes');
            "},
        ),
        (
            "NamedRepository.php",
            indoc::indoc! {"
                <?php

                namespace App;

                final class NamedRepository extends ShapeRepository
                {
                    private int $calls;

                    public function __construct()
                    {
                        parent::__construct('named');

                        $this->calls = 0;
                    }

                    public function calls(): int
                    {
                        return $this->calls + 1;
                    }
                }

                $shapes = new NamedRepository();
                echo $shapes->calls(), $shapes->name(), length($shapes->first()?->describe() ?? '');
            "},
        ),
        (
            "Stack.php",
            indoc::indoc! {"
                <?php

                namespace App;

                final class Stack
                {
                    public function size(int $step): int
                    {
                        return $step > 9 ? 9 + $step : missing($step);
                    }
                }

                class_alias(Stack::class, 'App\\Pile');
            "},
        ),
        (
            "Pile.php",
            indoc::indoc! {"
                <?php

                namespace App;

                class_exists(Stack::class);

                if (false) {
                    final class Pile
                    {
                        public function size(int $step): int
                        {
                            return $step - 9;
                        }
                    }
                }

                echo (new Pile())->size(9), (new Stack())->size(9);
            "},
        ),
        ("duplicate.php", "<?php\n\nnamespace App;\n\nfunction visitor(): int\n{\n    return 1 - 1;\n}\n"),
    ];

    fn create_orchestrator(workspace: &Path) -> Orchestrator<'static> {
        let php_version = PHPVersion::LATEST;

        Orchestrator::new(OrchestratorConfiguration {
            php_version,
            paths: vec![workspace.to_string_lossy().into_owned()],
            includes: Vec::new(),
            patches: Vec::new(),
            excludes: Vec::new(),
            extensions: vec!["php"],
            glob: GlobSettings::default(),
            parser_settings: ParserSettings::default(),
            analyzer_settings: Settings { version: php_version, ..Settings::default() },
            linter_settings: mago_linter::settings::Settings { php_version, ..Default::default() },
            guard_settings: mago_guard::settings::Settings::default(),
            formatter_settings: FormatSettings::default(),
            disable_default_analyzer_plugins: false,
            analyzer_plugins: Vec::new(),
            use_progress_bars: false,
            use_colors: false,
        })
    }

    fn get_file_ids(jobs: &[Job<'_>]) -> HashSet<FileId> {
        jobs.iter().map(|job| job.file.id).collect()
    }

    fn create_analysis(orchestrator: &Orchestrator<'_>) -> FileAnalysis {
        FileAnalysis {
            registry: orchestrator.get_analyzer_plugin_registry(),
            settings: orchestrator.config.analyzer_settings.clone(),
            parser_settings: orchestrator.config.parser_settings,
        }
    }

    fn judge_workspace(
        workspace: &Path,
        judge: impl FnOnce(
            &Orchestrator<'_>,
            Database<'_>,
            CodebaseMetadata,
            SymbolReferences,
            IssuePolicy,
            &[Job<'_>],
        ) -> Vec<Verdict>,
    ) -> Kills {
        let orchestrator = create_orchestrator(workspace);
        let mut database = orchestrator.load_database(workspace, true, None, None).unwrap();
        let mut files: Vec<_> = database.read_only().files().collect();
        files.sort_unstable_by(|left, right| left.name.cmp(&right.name));

        let registry = MutatorRegistry::default();
        let mut mutated_files = generate_all(files, &registry, PHPVersion::LATEST, ParserSettings::default(), || {});
        for mutated_file in &mut mutated_files {
            mutated_file.result.check_hierarchy(|_| true);
        }

        let jobs = create_jobs(&mutated_files, |_| true);
        let policy = IssuePolicy {
            minimum_fail_level: Level::Note,
            ignore_set: CompiledIgnoreSet::default(),
            baseline: None,
            parser_settings: ParserSettings::default(),
        };

        let prelude = PRELUDE.clone();
        database.merge_base(prelude.database);

        judge(&orchestrator, database, prelude.metadata, prelude.symbol_references, policy, &jobs)
            .into_iter()
            .map(|Verdict { file_index, mutant_index, code }| {
                let mutated_file = &mutated_files[file_index];
                let mutant = &mutated_file.result.mutants[mutant_index];
                let name = String::from_utf8_lossy(&mutated_file.file.name).into_owned();

                ((name, mutant_index), (mutant.mutator.to_string(), mutant.line.to_string(), code))
            })
            .collect()
    }

    #[test]
    fn judges_the_mutants_as_a_run_on_the_mutated_project_does() {
        let directory = tempfile::tempdir().unwrap();
        for (name, contents) in FILES {
            std::fs::write(directory.path().join(name), contents).unwrap();
        }

        let shared = judge_workspace(directory.path(), |orchestrator, database, metadata, _, policy, jobs| {
            let analysis = create_analysis(orchestrator);
            let project =
                Project::new(analysis, policy, database.read_only(), metadata, HashMap::new(), &get_file_ids(jobs))
                    .unwrap();

            judge_with_shared_project(&project, jobs).unwrap()
        });
        let full = judge_workspace(directory.path(), |orchestrator, database, metadata, references, policy, jobs| {
            judge_with_full_runs(orchestrator, database, &metadata, &references, &policy, jobs).unwrap()
        });

        let with_types = judge_workspace(directory.path(), |orchestrator, database, metadata, _, policy, jobs| {
            let analysis = create_analysis(orchestrator);
            let files = get_file_ids(jobs);
            let (project, types) =
                Project::with_types(analysis, policy, database.read_only(), metadata, HashMap::new(), &files, true)
                    .unwrap();

            assert_eq!(types.keys().copied().collect::<HashSet<_>>(), files);
            judge_with_shared_project(&project, jobs).unwrap()
        });

        assert_eq!(shared, full);
        assert_eq!(with_types, full);

        let codes: BTreeMap<_, _> =
            shared.iter().map(|((file, _), (mutator, _, code))| ((&**file, &**mutator), &**code)).collect();

        assert_eq!(codes[&("functions.php", "remove-logical-not")], "invalid-argument");
        assert_eq!(codes[&("functions.php", "remove-call")], "mixed-operand");
        assert_eq!(codes[&("Counts.php", "remove-call")], "unused-method");
        assert_eq!(codes[&("Shape.php", "reduce-visibility")], "mixed-operand");
    }

    /// Judges a project with the impact rule, and with a run on the whole mutated project.
    fn judge_both(files: &[Source]) -> [Kills; 2] {
        let directory = tempfile::tempdir().unwrap();
        for (name, contents) in files {
            std::fs::write(directory.path().join(name), format!("<?php\n\nnamespace App;\n\n{contents}\n")).unwrap();
        }

        let shared = judge_workspace(directory.path(), |orchestrator, database, metadata, _, policy, jobs| {
            let analysis = create_analysis(orchestrator);
            let files = get_file_ids(jobs);
            let project =
                Project::new(analysis, policy, database.read_only(), metadata, HashMap::new(), &files).unwrap();

            judge_with_shared_project(&project, jobs).unwrap()
        });
        let full = judge_workspace(directory.path(), |orchestrator, database, metadata, references, policy, jobs| {
            judge_with_full_runs(orchestrator, database, &metadata, &references, &policy, jobs).unwrap()
        });

        [shared, full]
    }

    #[test]
    fn judges_the_files_that_reach_a_declaration_by_another_name() {
        const TRAIT: Source = ("a.php", "trait T { public function foo(int $a = 1): int { return $a; } }");
        const CLASS: Source = ("a.php", "class C { public function foo(int $a = 1): int { return $a; } }");

        let cases: &[(&str, &[Source], &str)] = &[
            (
                "alias",
                &[TRAIT, ("b.php", "class C { use T { foo as bar; } }"), ("c.php", "echo (new C())->bar();")],
                "reduce-visibility",
            ),
            (
                "alias of an alias",
                &[
                    TRAIT,
                    ("b.php", "trait S { use T { foo as bar; } }"),
                    ("c.php", "class C { use S { bar as baz; } }"),
                    ("d.php", "echo (new C())->baz();"),
                ],
                "reduce-visibility",
            ),
            (
                "insteadof",
                &[
                    TRAIT,
                    ("b.php", "trait U { public function foo(): int { return 2; } }"),
                    ("c.php", "class C { use T, U { U::foo insteadof T; T::foo as other; } }"),
                    ("d.php", "echo (new C())->other(), (new C())->foo();"),
                ],
                "reduce-visibility",
            ),
            (
                "alias with a visibility",
                &[
                    ("a.php", "trait T { protected function foo(): int { return 1; } }"),
                    ("b.php", "class C { use T { foo as public bar; foo as protected baz; foo as qux; } }"),
                    (
                        "c.php",
                        "class D extends C { public function run(): int { return $this->baz() + $this->qux(); } }",
                    ),
                    ("d.php", "echo (new D())->bar(), (new D())->run();"),
                ],
                "reduce-visibility",
            ),
            (
                "alias in an anonymous class",
                &[
                    TRAIT,
                    ("b.php", "function make(): object { return new class { use T { foo as bar; } }; }"),
                    ("c.php", "$c = new class { use T { foo as bar; } }; echo $c->bar();"),
                ],
                "reduce-visibility",
            ),
            (
                "alias with the name of a constructor",
                &[TRAIT, ("b.php", "class C { use T { foo as __construct; } }"), ("c.php", "new C(1);")],
                "reduce-visibility",
            ),
            (
                "alias with the name of an implicit method",
                &[TRAIT, ("b.php", "class C { use T { foo as __invoke; } }"), ("c.php", "echo (new C())(1);")],
                "",
            ),
            (
                "class alias",
                &[
                    ("a.php", "class A { protected function foo(): int { return 1; } }"),
                    ("b.php", "class_alias(A::class, 'App\\B');"),
                    ("c.php", "class D extends B { public function run(): int { return $this->foo(); } }"),
                    ("d.php", "echo (new D())->run();"),
                ],
                "reduce-visibility",
            ),
            (
                "function alias",
                &[
                    ("a.php", "function is_text(int|string $a): bool { return !\\is_int($a); }"),
                    (
                        "b.php",
                        "use function App\\is_text as check; function f(int|string $a): int { return check($a) ? \\strlen($a) : 0; }",
                    ),
                ],
                "remove-logical-not",
            ),
            (
                "name in a constant",
                &[
                    CLASS,
                    ("b.php", "class K { public const NAME = 'foo'; }"),
                    ("c.php", "echo (new C())->{K::NAME}();"),
                ],
                "reduce-visibility",
            ),
            (
                "name in a constant with parts",
                &[
                    CLASS,
                    ("b.php", "class K { public const NAME = 'f' . 'oo'; }"),
                    ("c.php", "echo (new C())->{K::NAME}();"),
                ],
                "reduce-visibility",
            ),
            (
                "name in a callable",
                &[
                    ("a.php", "function is_text(int|string $a): bool { return !\\is_int($a); }"),
                    ("b.php", "class K { public const CHECK = 'App\\is_text'; }"),
                    (
                        "c.php",
                        "/** @param list<int|string> $a */ function f(array $a): void { foreach (\\array_filter($a, K::CHECK) as $b) { echo \\strlen($b); } }",
                    ),
                ],
                "remove-logical-not",
            ),
            (
                "name in a callable constant",
                &[
                    ("a.php", "class C { public static function foo(int $a = 1): int { return $a; } }"),
                    ("b.php", "class K { public const CALL = [C::class, 'foo']; public const TEXT = 'App\\C::foo'; }"),
                    ("c.php", "echo \\call_user_func(K::CALL, 1), \\call_user_func(K::TEXT, 1);"),
                ],
                "",
            ),
            (
                "name in a returned type",
                &[
                    CLASS,
                    ("b.php", "/** @return 'foo' */ function name(): string { return 'foo'; }"),
                    ("c.php", "echo (new C())->{name()}();"),
                ],
                "reduce-visibility",
            ),
            (
                "name in parts",
                &[CLASS, ("b.php", "$name = 'f' . 'oo'; echo (new C())->{$name}();")],
                "reduce-visibility",
            ),
        ];

        let mut faults = Vec::new();
        for (case, files, mutator) in cases {
            let [shared, full] = judge_both(files);
            let missed: Vec<_> = full.iter().filter(|(key, _)| !shared.contains_key(key)).collect();
            if shared != full {
                faults.push(format!("{case}: {missed:?}"));
            } else if !mutator.is_empty() && !full.values().any(|(name, ..)| name == mutator) {
                faults.push(format!("{case}: no kill of {mutator}: {full:?}"));
            }
        }

        assert!(faults.is_empty(), "{}", faults.join("\n"));
    }

    #[test]
    fn pragmas_go_with_their_statement() {
        let contents = indoc::indoc! {"
            <?php

            namespace App;

            function start(?int &$value, int $step): void
            {
                $value = $step;
            }

            function expected(int $a): int
            {
                // @mago-expect analysis:non-existent-function
                missing($a);
                // @mago-ignore analysis:non-existent-function
                missing($a);
                start(
                    $b,
                    1,
                );
                // @mago-expect analysis:non-existent-function
                missing($a);

                return $a + (int) $b;
            }

            function unwrapped(): void
            {
                echo \\trim(
                    // @mago-expect analysis:non-existent-function
                    missing(1),
                );
            }

            function hidden(): mixed
            {
                // @mago-expect analysis:undefined-variable
                start($value, $step);

                return $value;
            }
        "};
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("a.php"), contents).unwrap();

        let shared = judge_workspace(directory.path(), |orchestrator, database, metadata, _, policy, jobs| {
            let analysis = create_analysis(orchestrator);
            let project =
                Project::new(analysis, policy, database.read_only(), metadata, HashMap::new(), &get_file_ids(jobs))
                    .unwrap();

            judge_with_shared_project(&project, jobs).unwrap()
        });
        let full = judge_workspace(directory.path(), |orchestrator, database, metadata, references, policy, jobs| {
            judge_with_full_runs(orchestrator, database, &metadata, &references, &policy, jobs).unwrap()
        });
        assert_eq!(shared, full);

        let line_of = |text: &str| contents[..contents.find(text).unwrap()].lines().count().to_string();
        let get_codes = |name: &str| -> Vec<_> {
            shared
                .values()
                .filter(|(mutator, ..)| mutator == name)
                .map(|(_, line, code)| (line.clone(), &**code))
                .collect()
        };
        assert_eq!(
            get_codes("remove-call"),
            [(line_of("start(\n"), "undefined-variable"), (line_of("start($value, $step);"), "undefined-variable"),]
        );
        assert_eq!(get_codes("unwrap-call"), []);
    }

    #[test]
    fn an_issue_of_the_original_code_with_another_text_does_not_kill() {
        let contents = indoc::indoc! {"
            <?php

            namespace App;

            function compare(mixed $a, int $b): bool
            {
                return $a > $b;
            }

            function join(mixed $a): string
            {
                return 'a' . $a;
            }

            function negate(mixed $a): string
            {
                if (!\\is_string($a)) {
                    return '';
                }

                return \\trim($a);
            }
        "};
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("a.php"), contents).unwrap();

        let shared = judge_workspace(directory.path(), |orchestrator, database, metadata, _, policy, jobs| {
            let analysis = create_analysis(orchestrator);
            let project =
                Project::new(analysis, policy, database.read_only(), metadata, HashMap::new(), &get_file_ids(jobs))
                    .unwrap();

            judge_with_shared_project(&project, jobs).unwrap()
        });
        let full = judge_workspace(directory.path(), |orchestrator, database, metadata, references, policy, jobs| {
            judge_with_full_runs(orchestrator, database, &metadata, &references, &policy, jobs).unwrap()
        });
        assert_eq!(shared, full);

        let has_kill = |name: &str| shared.values().any(|(mutator, ..)| mutator == name);
        assert!(
            !has_kill("shift-comparison-boundary")
                && !has_kill("negate-comparison")
                && !has_kill("swap-concat-operands"),
            "{shared:?}"
        );
        assert!(has_kill("remove-logical-not"), "{shared:?}");
    }

    #[test]
    fn an_issue_that_only_names_the_mutation_does_not_kill() {
        let contents = indoc::indoc! {"
            <?php

            namespace App;

            /** @param list<string> $names */
            function first(array $names, ?string $name): string
            {
                while ($name === null) {
                    $name = $names[0] ?? 'none';
                }

                return $name;
            }

            function limit(int|string $a): int
            {
                if (!\\is_int($a) && !\\is_string($a)) {
                    return 0;
                }

                return (int) $a;
            }

            function size(string|false $text): int
            {
                if ($text === false) {
                    return 0;
                }

                return \\strlen($text);
            }
        "};
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("a.php"), contents).unwrap();

        let kills = judge_workspace(directory.path(), |orchestrator, database, metadata, _, policy, jobs| {
            let analysis = create_analysis(orchestrator);
            let project =
                Project::new(analysis, policy, database.read_only(), metadata, HashMap::new(), &get_file_ids(jobs))
                    .unwrap();

            judge_with_shared_project(&project, jobs).unwrap()
        });
        let get_codes = |name: &str, line: &str| {
            let kills = kills.values().filter(|(mutator, mutant_line, _)| mutator == name && mutant_line == line);

            kills.map(|(_, _, code)| &**code).collect::<Vec<_>>()
        };

        assert_eq!(get_codes("skip-loop", "8"), ["invalid-return-statement"], "{kills:?}");
        assert_eq!(get_codes("negate-logical-chain", "17"), ["never-return"], "{kills:?}");
        assert_eq!(get_codes("negate-comparison", "26"), ["false-argument"], "{kills:?}");
    }

    /// Calls `check` with the project, the scan of each mutant, and the file that it changes.
    fn for_each_scan(mut check: impl FnMut(&Project, &Mutant, CodebaseMetadata)) {
        let directory = tempfile::tempdir().unwrap();
        for (name, contents) in FILES {
            std::fs::write(directory.path().join(name), contents).unwrap();
        }

        let _ = judge_workspace(directory.path(), |orchestrator, database, _, _, policy, jobs| {
            let analysis = create_analysis(orchestrator);
            let builtin = CodebaseMetadata::new();
            let project =
                Project::new(analysis, policy, database.read_only(), builtin, HashMap::new(), &get_file_ids(jobs))
                    .unwrap();
            let mut arena = LocalArena::new();
            for job in jobs {
                for (_, mutant) in &job.mutants {
                    let (_, _, scan) = project.analysis.scan(&arena, &mutant.apply(job.file));
                    check(&project, mutant, scan);
                    arena.reset();
                }
            }

            Vec::new()
        });
    }

    #[test]
    fn swaps_give_the_codebase_of_a_new_build() {
        let mut codebase = None;
        let mut counts = [0, 0];
        let mut aliased = 0;
        for_each_scan(|project, mutant, scan| {
            let file_id = mutant.file_id;
            let original = project.scan_of(file_id);
            let impact = Impact::between(original, &scan, &project.codebase);
            let can_swap = project.can_swap(file_id, &scan, &impact);
            aliased += usize::from(can_swap && project.contested_files.contains(&file_id));
            counts[usize::from(can_swap)] += 1;
            if !can_swap {
                return;
            }

            let mut expected = project.build_codebase(file_id, scan.clone(), &impact);
            let expected_issues = expected.take_issues(true).len();
            let codebase = codebase.get_or_insert_with(|| project.codebase.clone());
            let mut swap = Swap::new(codebase, &project.merged, original, scan);

            assert!(swap.take_issues().len() <= expected_issues);
            assert!(*swap == expected, "{impact:?}");

            drop(swap);

            assert!(*codebase == project.codebase, "{impact:?}");
        });

        assert!(counts[0] > 5 && counts[1] > 50, "{counts:?}");
        assert!(aliased > 5, "{aliased}");
    }

    #[test]
    fn swap_ends_when_the_analysis_panics() {
        for_each_scan(|project, mutant, scan| {
            let file_id = mutant.file_id;
            let original = project.scan_of(file_id);
            let mut codebase = project.codebase.clone();
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let swap = Swap::new(&mut codebase, &project.merged, original, scan);

                std::panic::resume_unwind(Box::new(swap.class_likes.len()));
            }));

            assert!(result.is_err());
            assert!(codebase == project.codebase, "The undo is not complete.");
        });
    }

    #[test]
    fn replays_give_the_issues_of_a_full_analysis() {
        let arena = LocalArena::new();
        let mut replays = 0;
        for_each_scan(|project, mutant, scan| {
            let file_id = mutant.file_id;
            let original = project.scan_of(file_id);
            let impact = Impact::between(original, &scan, &project.codebase);
            if impact != Impact::File || !project.can_swap(file_id, &scan, &impact) {
                return;
            }

            let reuse = project.get_replay(mutant);
            replays += usize::from(matches!(reuse, FunctionReuse::Replay(..)));

            let file = mutant.apply(&project.database.get(&file_id).unwrap());
            let codebase = project.build_codebase(file_id, scan, &impact);
            let (program, resolved_names, _) = project.analysis.scan(&arena, &file);
            let analyze = |reuse| {
                let issues = project.analysis.analyze(&arena, &file, program, &resolved_names, &codebase, reuse);

                issues.unwrap().iter().cloned().collect::<Vec<_>>()
            };

            assert_eq!(analyze(reuse), analyze(FunctionReuse::None));
        });

        assert!(replays > 30, "{replays}");
    }
}
