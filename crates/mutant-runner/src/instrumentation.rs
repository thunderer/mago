use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::BTreeMap;

use mago_allocator::LocalArena;
use mago_database::file::File;
use mago_mutator::mutant::Mutant;
use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::cst::Block;
use mago_syntax::cst::MethodBody;
use mago_syntax::cst::Node;
use mago_syntax::cst::PropertyHook;
use mago_syntax::cst::PropertyHookBody;
use mago_syntax::cst::PropertyHookConcreteBody;
use mago_syntax::cst::PropertyHookConcreteExpressionBody;
use mago_syntax::parser::parse_file_with_settings;
use mago_syntax::settings::ParserSettings;
use mago_text_edit::ApplyResult;
use mago_text_edit::TextEdit;
use mago_text_edit::TextEditor;
use mago_text_edit::TextRange;

use crate::error::RunnerError;
use crate::runtime::HIT_FUNCTION;
use crate::site::BodySites;
use crate::site::Site;
use crate::site::SiteKind;
use crate::site::Sites;

/// The number of a probe, unique in a run.
pub type ProbeId = u32;

/// The largest number of probes for one mutant: for its function-like, and for its place in the body.
pub(crate) const PROBES_PER_MUTANT: ProbeId = 2;

/// The kinds of probes to add to the function-likes.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) struct ProbeSettings {
    /// Whether each mutant has a probe in front of its statement or its branch, and not only one in its function-like.
    pub(crate) site_reach: bool,
}

/// The probes that tell which tests can detect a mutant.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct MutantProbes {
    /// The probe at the start of the function-like of the mutant.
    pub function: ProbeId,
    /// The probe of the smallest part of the function-like that contains the mutant.
    pub site: ProbeId,
}

/// A source file with a probe in each function-like that contains a mutant.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct InstrumentedFile {
    /// The source with the probes, or `None` if no function-like contains a mutant.
    pub contents: Option<Vec<u8>>,
    /// The number of probes. Their identifiers follow each other from the given first one.
    pub probes: u32,
    /// The probes of each mutant, or `None` for a mutant that PHP executes when it loads the file.
    pub mutants: Vec<Option<MutantProbes>>,
}

#[derive(Debug)]
pub(crate) struct Target {
    span: Span,
    pub(crate) body: FunctionBody,
    probe: Option<ProbeId>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum FunctionBody {
    Block { left_brace: Span, right_brace: Span },
    GetExpression { arrow: Span, semicolon: Span },
    SetExpression { expression: Span },
}

/// The texts to add around parts of a source. A part can contain other parts.
#[derive(Debug, Default)]
struct Wrappers {
    /// The texts after a part, from the inner part to the outer one at each offset.
    closing: Vec<(Position, String)>,
    /// The texts in front of a part, from the outer part to the inner one at each offset.
    opening: Vec<(Position, String)>,
}

/// The offset of a text, and its order among the texts at this offset.
type Position = (u32, Reverse<u32>, i8);

/// Adds probes to each function, method, closure, and property hook of `file` that contains a mutant.
///
/// The mutants of an arrow function belong to the function-like that encloses it. The probes do not add lines.
///
/// # Errors
///
/// Returns an error if the source with the probes does not parse.
pub(crate) fn instrument(
    arena: &LocalArena,
    parser_settings: ParserSettings,
    probe_settings: ProbeSettings,
    file: &File,
    mutants: &[&Mutant],
    first_probe: ProbeId,
) -> Result<InstrumentedFile, RunnerError> {
    let program = parse_file_with_settings(arena, file, parser_settings);
    let mut targets = collect_targets(Node::Program(program));
    let owners: Vec<Option<usize>> = mutants.iter().map(|mutant| find_owner(&targets, mutant.span)).collect();

    for &owner in owners.iter().flatten() {
        targets[owner].probe = Some(first_probe);
    }

    let mut next_probe = first_probe;
    let mut opening = Vec::new();
    let mut closing = Vec::new();
    for target in &mut targets {
        if let Some(probe) = &mut target.probe {
            *probe = next_probe;
            next_probe += 1;

            let (start, end) = target.body.probe(*probe);
            opening.push(start);
            closing.extend(end);
        }
    }

    let probes: Vec<Option<MutantProbes>> = owners
        .iter()
        .map(|owner| owner.and_then(|owner| targets[owner].probe))
        .map(|probe| probe.map(|function| MutantProbes { function, site: function }))
        .collect();
    if next_probe == first_probe {
        return Ok(InstrumentedFile { contents: None, probes: 0, mutants: probes });
    }

    let sites = Sites::collect(Node::Program(program));
    let bodies: Vec<Option<&BodySites>> = mutants
        .iter()
        .zip(&owners)
        .map(|(mutant, owner)| {
            let body = targets[(*owner)?].body.content();
            let is_in_body = body.start <= mutant.span.start.offset && mutant.span.end.offset <= body.end;

            sites.get(body.start).filter(|_| is_in_body && !contains_yield(mutant))
        })
        .collect();

    let mut wrappers = Wrappers::default();
    let mut detailed_probes = probes.clone();
    let function_probes = next_probe - first_probe;
    if probe_settings.site_reach {
        wrappers.add_sites(mutants, &bodies, &mut detailed_probes, &mut next_probe);
    }

    let edits = [opening.clone(), wrappers.into_edits(), closing.clone()].concat();
    if let Some(contents) = apply(arena, parser_settings, file, edits) {
        return Ok(InstrumentedFile {
            contents: Some(contents),
            probes: next_probe - first_probe,
            mutants: detailed_probes,
        });
    }

    opening.extend(closing);
    match apply(arena, parser_settings, file, opening) {
        Some(contents) => Ok(InstrumentedFile { contents: Some(contents), probes: function_probes, mutants: probes }),
        None => Err(RunnerError::Instrumentation(String::from_utf8_lossy(&file.name).into_owned())),
    }
}

/// Applies the edits, or returns `None` if the result is not valid PHP.
fn apply(arena: &LocalArena, settings: ParserSettings, file: &File, edits: Vec<TextEdit>) -> Option<Vec<u8>> {
    let mut editor = TextEditor::new(&file.contents);
    if editor.apply_batch(edits, None::<fn(&[u8]) -> bool>) != ApplyResult::Applied {
        return None;
    }

    let instrumented = File::ephemeral(file.name.clone(), Cow::Owned(editor.finish()));
    let has_errors = parse_file_with_settings(arena, &instrumented, settings).has_errors();

    (!has_errors).then(|| instrumented.contents.into_owned())
}

/// Checks if a mutant can change whether its function is a generator, which PHP decides before the function runs.
fn contains_yield(mutant: &Mutant) -> bool {
    [&mutant.original, &mutant.replacement]
        .into_iter()
        .any(|code| code.windows(b"yield".len()).any(|text| text.eq_ignore_ascii_case(b"yield")))
}

impl Wrappers {
    fn wrap(&mut self, span: Span, rank: i8, start: String, end: String) {
        let (from, to) = (span.start.offset, span.end.offset);

        self.opening.push(((from, Reverse(to), rank), start));
        self.closing.push(((to, Reverse(from), -rank), end));
    }

    /// Adds a probe to the smallest place of each mutant. Mutants with the same place have the same probe.
    fn add_sites(
        &mut self,
        mutants: &[&Mutant],
        bodies: &[Option<&BodySites>],
        probes: &mut [Option<MutantProbes>],
        next_probe: &mut ProbeId,
    ) {
        let mut sites: BTreeMap<(u32, u32), ProbeId> = BTreeMap::new();
        for ((mutant, body), probes) in mutants.iter().zip(bodies).zip(probes) {
            let (Some(body), Some(probes)) = (body, probes) else {
                continue;
            };

            let Some(Site { span, kind }) = body.find_site(mutant) else {
                continue;
            };

            let probe = *sites.entry((span.start.offset, span.end.offset)).or_insert_with(|| {
                let probe = *next_probe;
                *next_probe += 1;

                let hit = format!("{HIT_FUNCTION}({probe})");
                match kind {
                    SiteKind::Statement => self.wrap(span, 0, format!("{hit}; "), String::new()),
                    SiteKind::SingleStatement => self.wrap(span, 0, format!("{{ {hit}; "), " }".to_string()),
                    SiteKind::Expression => self.wrap(span, 1, format!("({hit} ?? ("), "))".to_string()),
                }

                probe
            });
            probes.site = probe;
        }
    }

    fn into_edits(mut self) -> Vec<TextEdit> {
        self.closing.sort();
        self.opening.sort();

        self.closing
            .into_iter()
            .chain(self.opening)
            .map(|((offset, ..), text)| TextEdit::insert(offset, text))
            .collect()
    }
}

impl FunctionBody {
    /// Returns the range of the code that runs, without its braces, arrow, or semicolon.
    pub(crate) fn content(self) -> TextRange {
        match self {
            Self::Block { left_brace, right_brace } => TextRange::new(left_brace.end.offset, right_brace.start.offset),
            Self::GetExpression { arrow, semicolon } => TextRange::new(arrow.end.offset, semicolon.start.offset),
            Self::SetExpression { expression } => TextRange::new(expression.start.offset, expression.end.offset),
        }
    }

    /// Returns the edit in front of the code that runs, and the one after it.
    fn probe(self, probe: ProbeId) -> (TextEdit, Option<TextEdit>) {
        match self {
            Self::Block { left_brace, .. } => {
                (TextEdit::insert(left_brace.end.offset, format!(" {HIT_FUNCTION}({probe});")), None)
            }
            Self::GetExpression { arrow, semicolon } => (
                TextEdit::replace(arrow.to_range(), format!("{{ {HIT_FUNCTION}({probe}); return")),
                Some(TextEdit::insert(semicolon.end.offset, " }")),
            ),
            Self::SetExpression { expression } => (
                TextEdit::insert(expression.start.offset, format!("{HIT_FUNCTION}({probe}) ?? (")),
                Some(TextEdit::insert(expression.end.offset, ")")),
            ),
        }
    }
}

pub(crate) fn collect_targets(root: Node<'_, '_>) -> Vec<Target> {
    let mut targets = Vec::new();
    let mut stack = vec![root];

    while let Some(node) = stack.pop() {
        if let Some((span, body)) = get_target(node) {
            targets.push(Target { span, body, probe: None });
        }

        let start = stack.len();
        node.visit_children(|child| stack.push(child));
        stack[start..].reverse();
    }

    targets.sort_by_key(|target| target.span.start);

    targets
}

pub(crate) fn get_target(node: Node<'_, '_>) -> Option<(Span, FunctionBody)> {
    let block =
        |block: &Block<'_>| FunctionBody::Block { left_brace: block.left_brace, right_brace: block.right_brace };

    match node {
        Node::Function(function) => Some((function.span(), block(&function.body))),
        Node::Closure(closure) => {
            let span = closure.span();

            Some((span.from_start(span.start.forward(1)), block(&closure.body)))
        }
        Node::Method(method) => match &method.body {
            MethodBody::Concrete(body) => Some((method.span(), block(body))),
            MethodBody::Abstract(_) => None,
        },
        Node::PropertyHook(hook) => get_hook_body(hook).map(|body| (hook.span(), body)),
        _ => None,
    }
}

fn get_hook_body(hook: &PropertyHook<'_>) -> Option<FunctionBody> {
    match &hook.body {
        PropertyHookBody::Abstract(_) => None,
        PropertyHookBody::Concrete(PropertyHookConcreteBody::Block(block)) => {
            Some(FunctionBody::Block { left_brace: block.left_brace, right_brace: block.right_brace })
        }
        PropertyHookBody::Concrete(PropertyHookConcreteBody::Expression(PropertyHookConcreteExpressionBody {
            arrow,
            expression,
            semicolon,
        })) => Some(if hook.name.value.eq_ignore_ascii_case(b"get") {
            FunctionBody::GetExpression { arrow: *arrow, semicolon: *semicolon }
        } else {
            FunctionBody::SetExpression { expression: expression.span() }
        }),
    }
}

/// Finds the innermost function-like around `span`. The targets are in source order, so it is the last match.
pub(crate) fn find_owner(targets: &[Target], span: Span) -> Option<usize> {
    let end = targets.partition_point(|target| target.span.start <= span.start);

    targets[..end].iter().rposition(|target| span.end <= target.span.end && span.start < target.span.end)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::borrow::Cow;

    use indoc::indoc;
    use pretty_assertions::assert_eq;

    use mago_allocator::LocalArena;
    use mago_database::file::File;
    use mago_mutator::generator::generate;
    use mago_mutator::mutant::Mutant;
    use mago_mutator::registry::MutatorRegistry;
    use mago_names::resolver::NameResolver;
    use mago_php_version::PHPVersion;
    use mago_span::Position;
    use mago_span::Span;
    use mago_syntax::parser::parse_file;
    use mago_syntax::settings::ParserSettings;
    use mago_text_edit::TextEdit;

    use crate::instrumentation::InstrumentedFile;
    use crate::instrumentation::MutantProbes;
    use crate::instrumentation::ProbeSettings;
    use crate::instrumentation::instrument;

    const FUNCTIONS: ProbeSettings = ProbeSettings { site_reach: false };
    const SITES: ProbeSettings = ProbeSettings { site_reach: true };

    fn instrument_code(mutators: &[&str], code: &str) -> (InstrumentedFile, Vec<Mutant>) {
        instrument_with(FUNCTIONS, mutators, code)
    }

    fn instrument_with(probes: ProbeSettings, mutators: &[&str], code: &str) -> (InstrumentedFile, Vec<Mutant>) {
        let arena = LocalArena::new();
        let settings = ParserSettings::default();
        let file = File::ephemeral(Cow::Borrowed(b"code.php"), Cow::Owned(code.as_bytes().to_vec()));
        let program = parse_file(&arena, &file);
        let names = NameResolver::new(&arena).resolve(program);
        let registry = MutatorRegistry::build(&mutators.iter().copied().collect());
        let mutants = generate(&registry, PHPVersion::LATEST, settings, &file, program, &names).mutants;
        let references: Vec<&Mutant> = mutants.iter().collect();

        (instrument(&LocalArena::new(), settings, probes, &file, &references, 7).unwrap(), mutants)
    }

    fn get_function_probes(mutants: &[Option<MutantProbes>]) -> Vec<Option<u32>> {
        mutants.iter().map(|probes| probes.map(|probes| probes.function)).collect()
    }

    #[track_caller]
    fn assert_instrumented(mutators: &[&str], code: &str, expected: &str, probes: &[Option<u32>]) {
        let (instrumented, _) = instrument_code(mutators, code);
        let contents = String::from_utf8(instrumented.contents.unwrap()).unwrap();

        assert_eq!(contents.replace("\\Mago\\Mutate\\Runtime\\hit", "hit"), expected);
        assert_eq!(contents.lines().count(), code.lines().count());
        assert_eq!(get_function_probes(&instrumented.mutants), probes);
    }

    #[test]
    fn probes_use_the_function_of_the_runtime() {
        let (instrumented, _) =
            instrument_code(&["swap-arithmetic-operator"], "<?php function f($a) { return $a + 1; }");

        assert_eq!(instrumented.probes, 1);
        assert_eq!(
            String::from_utf8(instrumented.contents.unwrap()).unwrap(),
            "<?php function f($a) { \\Mago\\Mutate\\Runtime\\hit(7); return $a + 1; }"
        );
    }

    #[test]
    fn functions_and_methods_have_a_probe_if_they_contain_a_mutant() {
        assert_instrumented(
            &["swap-arithmetic-operator"],
            indoc! {"
                <?php

                function add(int $a, int $b): int
                {
                    return $a + $b + 1;
                }

                function same(int $a): int
                {
                    return $a;
                }

                abstract class Sum
                {
                    abstract public function none(): int;

                    final public static function add(int $a): int {
                        return $a + 1;
                    }
                }
            "},
            indoc! {"
                <?php

                function add(int $a, int $b): int
                { hit(7);
                    return $a + $b + 1;
                }

                function same(int $a): int
                {
                    return $a;
                }

                abstract class Sum
                {
                    abstract public function none(): int;

                    final public static function add(int $a): int { hit(8);
                        return $a + 1;
                    }
                }
            "},
            &[Some(7), Some(7), Some(8)],
        );
    }

    #[test]
    fn closures_and_nested_functions_have_their_own_probe() {
        assert_instrumented(
            &["swap-arithmetic-operator"],
            indoc! {"
                <?php

                function outer(int $a): Closure {
                    $a = $a + 1;

                    return static function () use ($a): int { return $a + 2; };
                }

                function wrapper(): void {
                    function inner(int $a): int { return $a + 3; }
                }
            "},
            indoc! {"
                <?php

                function outer(int $a): Closure { hit(7);
                    $a = $a + 1;

                    return static function () use ($a): int { hit(8); return $a + 2; };
                }

                function wrapper(): void {
                    function inner(int $a): int { hit(9); return $a + 3; }
                }
            "},
            &[Some(7), Some(8), Some(9)],
        );
    }

    #[test]
    fn a_mutant_of_a_whole_closure_belongs_to_the_enclosing_function() {
        let code = "<?php function f() { array_map(function ($a) { return $a; }, [1]); }";
        let (instrumented, mutants) = instrument_code(&["remove-call"], code);

        assert_eq!(mutants.len(), 1);
        assert_eq!(get_function_probes(&instrumented.mutants), [Some(7)]);
        assert!(instrumented.contents.unwrap().starts_with(b"<?php function f() { \\Mago"));
    }

    #[test]
    fn arrow_functions_use_the_probe_of_the_enclosing_function() {
        assert_instrumented(
            &["swap-arithmetic-operator"],
            "<?php function f() { return fn($a) => fn($b) => $a + $b; }\n$f = fn($a) => $a + 1;\n",
            "<?php function f() { hit(7); return fn($a) => fn($b) => $a + $b; }\n$f = fn($a) => $a + 1;\n",
            &[Some(7), None],
        );
    }

    #[test]
    fn property_hooks_have_a_probe() {
        assert_instrumented(
            &["swap-arithmetic-operator"],
            indoc! {"
                <?php

                class Hooks
                {
                    public int $block { get { return $this->block + 1; } set(int $value) { $this->block = $value + 2; } }
                    public int $short {
                        get => $this->short + 3;
                        set => $value + 4;
                    }
                    public array $reference { &get => $this->list[1 + 1]; }
                }
            "},
            indoc! {"
                <?php

                class Hooks
                {
                    public int $block { get { hit(7); return $this->block + 1; } set(int $value) { hit(8); $this->block = $value + 2; } }
                    public int $short {
                        get { hit(9); return $this->short + 3; }
                        set => hit(10) ?? ($value + 4);
                    }
                    public array $reference { &get { hit(11); return $this->list[1 + 1]; } }
                }
            "},
            &[Some(7), Some(8), Some(9), Some(10), Some(11)],
        );
    }

    #[test]
    fn signatures_belong_to_their_function() {
        assert_instrumented(
            &["swap-arithmetic-operator", "reduce-visibility"],
            "<?php final class A { public function f($a = 1 + 2) {} }",
            "<?php final class A { public function f($a = 1 + 2) { hit(7);} }",
            &[Some(7), Some(7)],
        );
    }

    #[test]
    fn code_outside_functions_has_no_probe() {
        let (instrumented, mutants) =
            instrument_code(&["swap-arithmetic-operator"], "<?php $a = 1 + $b;\nif ($a + 1) { echo $a + 2; }\n");

        assert_eq!(mutants.len(), 3);
        assert_eq!(instrumented, InstrumentedFile { contents: None, probes: 0, mutants: vec![None, None, None] });
    }

    /// Asserts the text of the only function body, with short names of the runtime functions, and the site of each mutant.
    #[track_caller]
    fn assert_sites(mutators: &[&str], body: &str, expected: &str, sites: &[u32]) {
        let code = format!("<?php\nfunction f($a, $b, &$c) {{ {body} }}\n");
        let (instrumented, _) = instrument_with(SITES, mutators, &code);
        let contents = String::from_utf8(instrumented.contents.unwrap()).unwrap();
        let contents = contents.replace("\\Mago\\Mutate\\Runtime\\hit", "hit");

        assert_eq!(contents, format!("<?php\nfunction f($a, $b, &$c) {{ hit(7); {expected} }}\n"));
        assert_eq!(instrumented.mutants.iter().flatten().map(|probes| probes.site).collect::<Vec<_>>(), sites);
        assert!(instrumented.mutants.iter().flatten().all(|probes| probes.function == 7));
    }

    #[test]
    fn statements_have_a_probe_if_they_contain_a_mutant() {
        assert_sites(
            &["swap-arithmetic-operator", "remove-call"],
            "g(); $x = $a + 1 + 2; return $x;",
            "hit(8); g(); hit(9); $x = $a + 1 + 2; return $x;",
            &[8, 9, 9],
        );
        assert_sites(
            &["swap-arithmetic-operator"],
            "if ($a + 1) { echo $a + 2; } else { return $a + 3; }",
            "hit(8); if ($a + 1) { hit(9); echo $a + 2; } else { hit(10); return $a + 3; }",
            &[8, 9, 10],
        );
        assert_sites(
            &["swap-arithmetic-operator"],
            "for ($i = 0; $i < $a + 1; $i++): echo $i + 2; endfor; try { g($a + 3); } finally { unset($a[1 + $b]); }",
            "hit(8); for ($i = 0; $i < $a + 1; $i++): hit(9); echo $i + 2; endfor; \
             try { hit(10); g($a + 3); } finally { hit(11); unset($a[1 + $b]); }",
            &[8, 9, 10, 11],
        );
        assert_sites(
            &["swap-arithmetic-operator"],
            "switch ($a) { case 1: return $a + 1; case $a + 2: default: $b = $a + 3; }",
            "hit(9); switch ($a) { case 1: hit(8); return $a + 1; case $a + 2: default: hit(10); $b = $a + 3; }",
            &[8, 9, 10],
        );
    }

    #[test]
    fn branches_without_braces_get_braces_for_their_probe() {
        assert_sites(
            &["swap-arithmetic-operator"],
            "if ($a) if ($b) return $a + 1; else return $a + 2; else if ($c + 3) return 4; while ($a) $a = $a + 5;",
            "if ($a) if ($b) { hit(8); return $a + 1; } else { hit(9); return $a + 2; } \
             else { hit(10); if ($c + 3) return 4; } while ($a) { hit(11); $a = $a + 5; }",
            &[8, 9, 10, 11],
        );
        assert_sites(
            &["swap-arithmetic-operator"],
            "if ($a) if ($b + 1) return $b + 2;",
            "if ($a) { hit(8); if ($b + 1) { hit(9); return $b + 2; } }",
            &[8, 9],
        );
    }

    #[test]
    fn expressions_that_do_not_always_run_have_a_probe() {
        assert_sites(
            &["swap-arithmetic-operator"],
            "return $a ? $a + 1 : ($b ?: $a + 2);",
            "return $a ? (hit(8) ?? ($a + 1)) : ($b ?: (hit(9) ?? ($a + 2)));",
            &[8, 9],
        );
        assert_sites(
            &["swap-arithmetic-operator"],
            "return $a && $a + 1 || ($b ?? $a + 2) and $c[$a + 3];",
            "return $a && (hit(8) ?? ($a + 1)) || ($b ?? (hit(9) ?? ($a + 2))) and (hit(10) ?? ($c[$a + 3]));",
            &[8, 9, 10],
        );
        assert_sites(
            &["swap-arithmetic-operator"],
            "$b ??= $a + 1; return match ($a + 2) { $a + 3 => $a + 4, default => throw g($a + 5) };",
            "$b ??= (hit(8) ?? ($a + 1)); hit(9); return match ($a + 2) \
             { $a + 3 => (hit(10) ?? ($a + 4)), default => (hit(11) ?? (throw g($a + 5))) };",
            &[8, 9, 9, 10, 11],
        );
        assert_sites(
            &["swap-arithmetic-operator"],
            "if ($a) { } elseif ($a + 1) { } return fn($x = 1 + 2) => fn&() => $x + 3;",
            "if ($a) { } elseif ((hit(8) ?? ($a + 1))) { } hit(9); return fn($x = 1 + 2) => (hit(10) ?? (fn&() => $x + 3));",
            &[8, 9, 10],
        );
    }

    #[test]
    fn code_that_cannot_have_a_probe_uses_the_one_around_it() {
        assert_sites(
            &["swap-arithmetic-operator"],
            "echo \"{$a[$b ? 1 + $a : 2]}\"; assert($a && $b + 1); return new class { const X = 1 ? 2 + 3 : 4; };",
            "hit(8); echo \"{$a[$b ? 1 + $a : 2]}\"; hit(9); assert($a && $b + 1); \
             hit(10); return new class { const X = 1 ? 2 + 3 : 4; };",
            &[8, 9, 10],
        );
        assert_sites(&["swap-arithmetic-operator"], "?><?= $a + 1 ?>x<?php", "?><?= $a + 1 ?>x<?php", &[7]);
        assert_sites(
            &["swap-arithmetic-operator"],
            "if ($a) return $a + 1 ?>x<?php",
            "hit(8); if ($a) return $a + 1 ?>x<?php",
            &[8],
        );
    }

    #[test]
    fn a_removed_clause_has_the_probe_of_its_first_statement() {
        assert_sites(
            &["remove-catch"],
            "try { g(); } catch (A) { h(); g(); } catch (B $b) { ; { return 1; } } finally { g(); }",
            "try { g(); } catch (A) { hit(8); h(); g(); } catch (B $b) { ; { hit(9); return 1; } } finally { g(); }",
            &[8, 9],
        );
        assert_sites(
            &["remove-match-arm"],
            "return match ($a) { 1 => g(), self::X, -2 => h(), $b === null => 3, default => 4 };",
            "hit(9); return match ($a) { 1 => (hit(8) ?? (g())), self::X, -2 => h(), $b === null => (hit(10) ?? (3)), \
             default => (hit(11) ?? (4)) };",
            &[8, 9, 9, 10, 11],
        );
    }

    #[test]
    fn a_removed_clause_without_a_probe_uses_the_one_around_it() {
        assert_sites(
            &["remove-catch"],
            "try { g(); } catch (A) { function h() {} g(); } catch (B) { g(); }",
            "hit(8); try { g(); } catch (A) { function h() {} g(); } catch (B) { hit(9); g(); }",
            &[8, 9],
        );
        assert_sites(
            &["remove-match-arm"],
            "return match (true) { g($a) => 1, $a instanceof B => 2, default => 3 };",
            "hit(8); return match (true) { g($a) => 1, $a instanceof B => (hit(9) ?? (2)), default => (hit(10) ?? (3)) };",
            &[8, 9, 10],
        );
    }

    #[test]
    fn a_change_around_a_clause_keeps_its_own_probe() {
        let code = "<?php function f($a) { try { g(); } catch (A) { h(); } finally {} g(); }";
        let start = code.find("try").unwrap();
        let clause = code.find("catch").unwrap();
        let end = code.rfind(" finally").unwrap();
        let find_site = |start: usize, end: usize, replacement: &str| {
            let file = File::ephemeral(Cow::Borrowed(b"code.php"), Cow::Owned(code.as_bytes().to_vec()));
            let mut mutant = instrument_with(SITES, &["remove-catch"], code).1.remove(0);
            mutant.span = Span::new(file.id, Position::new(start as u32), Position::new(end as u32));
            mutant.edits = vec![TextEdit::replace(mutant.span.to_range(), replacement.as_bytes().to_vec())];
            mutant.replacement = replacement.as_bytes().to_vec();

            let arena = LocalArena::new();
            let instrumented = instrument(&arena, ParserSettings::default(), SITES, &file, &[&mutant], 7).unwrap();
            String::from_utf8(instrumented.contents.unwrap()).unwrap().replace("\\Mago\\Mutate\\Runtime\\hit", "hit")
        };

        let of_statement = "<?php function f($a) { hit(7); hit(8); try { g(); } catch (A) { h(); } finally {} g(); }";
        assert_eq!(find_site(start, end, ""), of_statement);
        assert_eq!(find_site(clause, end, "catch (A) { g(); }"), of_statement);
        assert_eq!(
            find_site(clause, end, ""),
            "<?php function f($a) { hit(7); try { g(); } catch (A) { hit(8); h(); } finally {} g(); }"
        );
    }

    #[test]
    fn functions_with_state_or_jumps_keep_the_tests_of_the_function() {
        for body in [
            "static $x = 1; $x = $x + 1;",
            "global $x; $x = $x + 1;",
            "self::$x ??= $a + 1;",
            "$GLOBALS['x'] = $a + 1;",
            "$a = $a + 1; again: g(); goto again;",
        ] {
            assert_sites(&["swap-arithmetic-operator"], body, body, &[7]);
        }

        let body = "if ($a) { $x = $a + 1; return yield $a; } g();";
        let expected = "if ($a) { hit(8); $x = $a + 1; return yield $a; } g();";
        assert_sites(&["remove-return", "swap-arithmetic-operator"], body, expected, &[8, 7]);
    }

    #[test]
    fn closures_have_their_own_sites() {
        let code = "<?php function f($a) { static $x; return function () use ($a) { if ($a) { return $a + 1; } }; }";
        let (instrumented, _) = instrument_with(SITES, &["swap-arithmetic-operator"], code);
        let contents = String::from_utf8(instrumented.contents.unwrap()).unwrap();

        assert!(contents.contains("{ \\Mago\\Mutate\\Runtime\\hit(8); return $a + 1; }"), "{contents}");
        assert_eq!(instrumented.mutants, [Some(MutantProbes { function: 7, site: 8 })]);
        assert_eq!(instrumented.probes, 2);
    }

    #[test]
    fn property_hooks_have_sites() {
        let code =
            "<?php class A { public int $x { get =>$this->x ? $this->x + 1 : 0; set => $value ? $value + 2 : 3; } }";
        let (instrumented, _) = instrument_with(SITES, &["swap-arithmetic-operator"], code);
        let contents = String::from_utf8(instrumented.contents.unwrap()).unwrap();

        assert_eq!(
            contents.replace("\\Mago\\Mutate\\Runtime\\hit", "hit"),
            "<?php class A { public int $x { get { hit(7); return$this->x ? (hit(9) ?? ($this->x + 1)) : 0; } \
             set => hit(8) ?? ($value ? (hit(10) ?? ($value + 2)) : 3); } }"
        );
    }
}
