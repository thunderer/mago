//! Reuse of the analysis of the functions that an edit of their file does not touch.
//!
//! [`Analyzer::with_function_capture`] keeps what the analysis of each function and each method leaves behind, and
//! [`Analyzer::with_function_replay`] puts it back for an edited version of the file.
//!
//! [`Analyzer::with_function_capture`]: crate::Analyzer::with_function_capture
//! [`Analyzer::with_function_replay`]: crate::Analyzer::with_function_replay

use std::cell::RefCell;

use foldhash::HashMap;
use foldhash::HashSet;

use mago_allocator::Arena;
use mago_codex::reference::SymbolReferences;
use mago_collector::PragmaState;
use mago_database::file::FileId;
use mago_reporting::Issue;
use mago_span::HasSpan;
use mago_span::Span;
use mago_word::Word;
use mago_word::WordSet;

use crate::analyzable::Analyzable;
use crate::artifacts::AnalysisArtifacts;
use crate::context::Context;
use crate::context::block::BlockContext;
use crate::error::AnalysisError;
use crate::readonly::PendingReadonlyPropertyWrite;

/// The analyses of the functions and the methods of one file.
#[derive(Debug, Default)]
pub struct FunctionAnalyses {
    /// The end of each function by its start, and its analysis if another version of the file can use it.
    functions: HashMap<u32, (u32, Option<FunctionAnalysis>)>,
}

/// A replaced range of a file.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct SourceEdit {
    start: u32,
    end: u32,
    new_end: u32,
    moves_lines: bool,
}

/// What an analyzer does with the analyses of functions.
#[derive(Debug, Clone, Copy)]
pub(crate) enum FunctionReuse<'ctx> {
    Capture(&'ctx RefCell<FunctionAnalyses>),
    Replay(&'ctx FunctionAnalyses, SourceEdit),
}

/// Everything that the analysis of a function adds to the state of the analysis of its file.
#[derive(Debug)]
struct FunctionAnalysis {
    issues: Vec<Issue>,
    pragmas_before: Vec<PragmaState>,
    pragmas_after: Vec<PragmaState>,
    /// Whether the function can see the number of a line, for example in the name of a closure.
    has_lines: bool,
    initialized_properties: Option<WordSet>,
    called_methods: Option<HashSet<Word>>,
    calls_parent_constructor: Option<bool>,
    parent_initializer: Option<Word>,
    constructor_returns: Vec<(Span, (WordSet, HashSet<Word>))>,
    symbol_references: SymbolReferences,
    readonly_property_writes: Vec<PendingReadonlyPropertyWrite>,
}

impl FunctionAnalyses {
    /// Whether an edit changes only the inside of one function, so that the other functions can keep their analysis.
    ///
    /// `contents` is the original file.
    #[must_use]
    pub fn contain(&self, edit: &SourceEdit, contents: &[u8]) -> bool {
        if edit.moves_lines && has_word(contents, b"__line__", 0) {
            return false;
        }

        self.functions.iter().any(|(&start, &(end, _))| start < edit.start && edit.end < end)
    }
}

impl SourceEdit {
    /// Creates the edit that puts `replacement` in the place of `original`, which starts at the offset `start`.
    #[must_use]
    pub fn new(start: u32, original: &[u8], replacement: &[u8]) -> Self {
        let count_lines = |text: &[u8]| text.split(|&byte| byte == b'\n').count();

        Self {
            start,
            end: start + original.len() as u32,
            new_end: start + replacement.len() as u32,
            moves_lines: count_lines(original) != count_lines(replacement),
        }
    }

    fn shift(&self, offset: &mut u32) {
        if *offset >= self.end {
            *offset = *offset - self.end + self.new_end;
        }
    }

    pub(crate) fn shift_span(&self, span: &mut Span) {
        self.shift(&mut span.start.offset);
        self.shift(&mut span.end.offset);
    }

    fn shift_issue(&self, issue: &mut Issue, file_id: FileId) {
        for annotation in &mut issue.annotations {
            if annotation.span.file_id == file_id {
                self.shift_span(&mut annotation.span);
            }
        }

        for edit in issue.edits.get_mut(&file_id).into_iter().flatten() {
            self.shift(&mut edit.range.start);
            self.shift(&mut edit.range.end);
        }
    }

    /// Returns the original start of a function in the edited file, or `None` if the edit touches one of its lines.
    fn get_original_start(&self, contents: &[u8], span: Span) -> Option<u32> {
        let (between, start) = if span.end.offset <= self.start {
            (span.end.offset..self.start, span.start.offset)
        } else if span.start.offset >= self.new_end {
            (self.new_end..span.start.offset, span.start.offset - self.new_end + self.end)
        } else {
            return None;
        };

        contents[between.start as usize..between.end as usize].contains(&b'\n').then_some(start)
    }
}

/// Analyzes a function or a method, or puts back its analysis from another version of the file.
///
/// `class` and `name` are the names of a method, and empty for a function.
pub(crate) fn analyze_function<'ctx, 'ast, 'arena, A, F>(
    function: &'ast F,
    (class, name): (Word, Word),
    context: &mut Context<'ctx, 'arena, A>,
    block_context: &mut BlockContext<'ctx>,
    artifacts: &mut AnalysisArtifacts,
) -> Result<(), AnalysisError>
where
    A: Arena,
    F: Analyzable<'ast, 'arena> + HasSpan,
{
    let Some(reuse) = context.function_reuse.take() else {
        return function.analyze(context, block_context, artifacts);
    };

    let is_reusable = !class.as_bytes().starts_with(b"{")
        && !context.collector.is_recording()
        && !artifacts.has_expression_type_checkpoints();
    let span = function.span();
    match reuse {
        FunctionReuse::Capture(analyses) if is_reusable => {
            let captured = capture(function, (class, name), context, block_context, artifacts)?;
            let mut analyses = analyses.borrow_mut();
            let is_repeated = analyses.functions.contains_key(&span.start.offset);
            analyses.functions.insert(span.start.offset, (span.end.offset, captured.filter(|_| !is_repeated)));
        }
        FunctionReuse::Replay(analyses, edit) if is_reusable && !artifacts.retains_completed_expression_types() => {
            let reused = edit
                .get_original_start(&context.source_file.contents, span)
                .and_then(|start| analyses.functions.get(&start))
                .and_then(|(_, analysis)| analysis.as_ref())
                .filter(|analysis| {
                    !(analysis.has_lines && edit.moves_lines && span.start.offset >= edit.new_end)
                        && analysis.pragmas_before == context.collector.get_pragma_states()
                });

            match reused {
                Some(reused) => replay(reused, edit, (class, name), context, artifacts),
                None => function.analyze(context, block_context, artifacts)?,
            }
        }
        _ => function.analyze(context, block_context, artifacts)?,
    }

    context.function_reuse = Some(reuse);

    Ok(())
}

fn capture<'ctx, 'ast, 'arena, A, F>(
    function: &'ast F,
    (class, name): (Word, Word),
    context: &mut Context<'ctx, 'arena, A>,
    block_context: &mut BlockContext<'ctx>,
    artifacts: &mut AnalysisArtifacts,
) -> Result<Option<FunctionAnalysis>, AnalysisError>
where
    A: Arena,
    F: Analyzable<'ast, 'arena> + HasSpan,
{
    let scope = context.scope.clone();
    let pragmas_before = context.collector.get_pragma_states();
    let issue_count = context.collector.get_issues().len();
    let write_count = artifacts.pending_readonly_property_writes.len();
    let known_returns: HashSet<(Word, Span)> = artifacts.constructor_returns.keys().copied().collect();
    let known_references = std::mem::take(&mut artifacts.symbol_references);

    function.analyze(context, block_context, artifacts)?;

    let symbol_references = std::mem::replace(&mut artifacts.symbol_references, known_references);
    artifacts.symbol_references.extend(symbol_references.clone());
    if context.scope != scope {
        return Ok(None);
    }

    let span = function.span();
    let source = &context.source_file.contents[span.start.offset as usize..span.end.offset as usize];
    let key = (class, name);

    Ok(Some(FunctionAnalysis {
        issues: context.collector.get_issues().iter().skip(issue_count).cloned().collect(),
        pragmas_before,
        pragmas_after: context.collector.get_pragma_states(),
        has_lines: has_lines(source),
        initialized_properties: artifacts.method_initialized_properties.get(&key).cloned(),
        called_methods: artifacts.method_calls_this_methods.get(&key).cloned(),
        calls_parent_constructor: artifacts.method_calls_parent_constructor.get(&key).copied(),
        parent_initializer: artifacts.method_calls_parent_initializer.get(&key).copied(),
        constructor_returns: artifacts
            .constructor_returns
            .iter()
            .filter(|(key, _)| key.0 == class && !known_returns.contains(key))
            .map(|((_, span), state)| (*span, state.clone()))
            .collect(),
        symbol_references,
        readonly_property_writes: artifacts.pending_readonly_property_writes[write_count..].to_vec(),
    }))
}

fn replay<A>(
    analysis: &FunctionAnalysis,
    edit: SourceEdit,
    (class, name): (Word, Word),
    context: &mut Context<'_, '_, A>,
    artifacts: &mut AnalysisArtifacts,
) where
    A: Arena,
{
    let file_id = context.source_file.id;
    for issue in &analysis.issues {
        let mut issue = issue.clone();
        edit.shift_issue(&mut issue, file_id);
        context.collector.restore_issue(issue);
    }

    context.collector.restore_pragma_states(&analysis.pragmas_after);

    let key = (class, name);
    if let Some(properties) = &analysis.initialized_properties {
        artifacts.method_initialized_properties.insert(key, properties.clone());
    }

    if let Some(methods) = &analysis.called_methods {
        artifacts.method_calls_this_methods.insert(key, methods.clone());
    }

    if let Some(calls_parent_constructor) = analysis.calls_parent_constructor {
        artifacts.method_calls_parent_constructor.insert(key, calls_parent_constructor);
    }

    if let Some(parent_initializer) = analysis.parent_initializer {
        artifacts.method_calls_parent_initializer.insert(key, parent_initializer);
    }

    for (span, state) in &analysis.constructor_returns {
        let mut span = *span;
        edit.shift_span(&mut span);
        artifacts.constructor_returns.insert((class, span), state.clone());
    }

    artifacts.symbol_references.extend(analysis.symbol_references.clone());
    for write in &analysis.readonly_property_writes {
        artifacts.pending_readonly_property_writes.push(write.shifted(&edit, file_id));
    }
}

/// Whether the source of a function can have a name or a value with the number of a line.
fn has_lines(source: &[u8]) -> bool {
    has_word(source, b"__line__", 0)
        || has_word(source, b"function", 1)
        || has_word(source, b"fn", 0)
        || has_word(source, b"class", 0)
}

/// Whether the lowercase `word` occurs more than `count` times in the source, in any case.
fn has_word(source: &[u8], word: &[u8], count: usize) -> bool {
    source.windows(word.len()).filter(|window| window.eq_ignore_ascii_case(word)).count() > count
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::borrow::Cow;

    use mago_allocator::LocalArena;
    use mago_codex::populator::populate_codebase;
    use mago_codex::scanner::scan_program;
    use mago_database::file::File;
    use mago_names::resolver::NameResolver;
    use mago_syntax::parser::parse_file;

    use crate::Analyzer;
    use crate::analysis_result::AnalysisResult;
    use crate::plugin::PluginRegistry;
    use crate::settings::Settings;

    use super::*;

    const SOURCE: &str = "<?php

/** @mago-expect analysis:non-existent-function */
class A
{
    private readonly int $a;
    private int $unused = 1;

    public function __construct(bool $b)
    {
        $this->b($b);
        if ($b) {
            return;
        }

        $this->a = missing(1);
    }

    private function b(bool $b): void
    {
        echo EDIT;
        $this->a = 1;
    }

    // @mago-expect analysis:invalid-return-statement(2)
    public function c(): int
    {
        missing(2);
        return 'c';
    }

    public function line(): string
    {
        return __LINE__;
    }

    public function closure(): int
    {
        return fn(int $a): int => $a;
    }
}

function last(): int
{
    // @mago-ignore analysis:invalid-return-statement
    return new class { public function __construct() { missing(3); } };
}

function nested(): int { function inner(): void { missing(4); } return ''; }
";

    fn get_issues(source: &str, reuse: Option<FunctionReuse<'_>>) -> Vec<Issue> {
        let arena = LocalArena::new();
        let file = File::ephemeral(Cow::Borrowed(b"a.php"), Cow::Owned(source.as_bytes().to_vec()));
        let program = parse_file(&arena, &file);
        assert!(!program.has_errors(), "{:?}", program.errors);

        let resolved_names = NameResolver::new(&arena).resolve(program);
        let settings = Settings { find_unused_definitions: true, ..Settings::default() };
        let mut codebase = scan_program(&arena, &file, program, &resolved_names, settings.version);
        let mut references = SymbolReferences::new();
        populate_codebase(&mut codebase, &mut references, WordSet::default(), HashSet::default());

        let registry = PluginRegistry::with_library_providers();
        let mut result = AnalysisResult::new(references);
        let mut analyzer = Analyzer::new(&arena, &file, &resolved_names, &codebase, &registry, settings);
        analyzer.function_reuse = reuse;
        analyzer.analyze(program, &mut result).unwrap();

        result.issues.iter().cloned().collect()
    }

    fn capture_analyses() -> FunctionAnalyses {
        let analyses = RefCell::new(FunctionAnalyses::default());
        let issues = get_issues(SOURCE, Some(FunctionReuse::Capture(&analyses)));

        assert_eq!(issues, get_issues(SOURCE, None));
        assert!(issues.len() > 5, "{issues:?}");

        analyses.into_inner()
    }

    fn edit(original: &str, replacement: &str) -> (String, SourceEdit) {
        let start = SOURCE.find(original).unwrap() as u32;

        (SOURCE.replacen(original, replacement, 1), SourceEdit::new(start, original.as_bytes(), replacement.as_bytes()))
    }

    #[test]
    fn replay_is_equal_to_a_full_analysis() {
        let analyses = capture_analyses();
        for (original, replacement) in [
            ("EDIT", "'a'"),
            ("echo EDIT;", ""),
            ("echo EDIT;", "echo 1;\n\n        echo missing(5);"),
            ("echo EDIT;\n        ", ""),
            ("missing(1)", "1"),
            ("missing(2);", ""),
            ("return;", "$this->a = 2; return;"),
            ("return 'c';", "return 1;"),
            ("'';", "'long';"),
            ("missing(3);", "\n"),
        ] {
            let (source, edit) = edit(original, replacement);
            assert!(analyses.contain(&edit, SOURCE.as_bytes()) || edit.moves_lines, "{original}");

            assert_eq!(
                get_issues(&source, Some(FunctionReuse::Replay(&analyses, edit))),
                get_issues(&source, None),
                "{original} {replacement}"
            );
        }
    }

    #[test]
    fn replay_uses_the_analyses_of_the_original() {
        let mut analyses = capture_analyses();
        for (_, analysis) in analyses.functions.values_mut() {
            for issue in analysis.iter_mut().flat_map(|analysis| &mut analysis.issues) {
                issue.message = Cow::Borrowed("replayed");
            }
        }

        let (source, edit) = edit("EDIT", "'a'");
        let issues = get_issues(&source, Some(FunctionReuse::Replay(&analyses, edit)));

        assert!(issues.iter().filter(|issue| issue.message == "replayed").count() > 2, "{issues:?}");
    }

    #[test]
    fn edits_outside_of_a_function_have_no_replay() {
        let analyses = capture_analyses();
        for (original, replacement, expected) in [
            ("EDIT", "1", true),
            ("missing(3)", "missing(5)", true),
            ("$unused = 1", "$unused = 2", false),
            ("function last(): int", "function first(): int", false),
            ("echo EDIT;", "\n", false),
        ] {
            assert_eq!(analyses.contain(&edit(original, replacement).1, SOURCE.as_bytes()), expected, "{original}");
        }
    }
}
