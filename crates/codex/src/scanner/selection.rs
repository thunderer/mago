use std::collections::HashMap;
use std::collections::HashSet;

use mago_allocator::Arena;
use mago_database::file::File;
use mago_names::ResolvedNames;
use mago_php_version::PHPVersion;
use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::cst::Argument;
use mago_syntax::cst::AttributeList;
use mago_syntax::cst::Call;
use mago_syntax::cst::ClassLikeMember;
use mago_syntax::cst::EnumCaseItem;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Literal;
use mago_syntax::cst::LocalIdentifier;
use mago_syntax::cst::Program;
use mago_syntax::cst::Property;
use mago_syntax::cst::Sequence;
use mago_syntax::cst::Statement;

use crate::scanner::Context;
use crate::scanner::version_claim::evaluate_version_attributes;

/// The declarations of a set of programs that a scan for one PHP version must ignore, and the
/// keys that more than one declaration claims for that version.
///
/// A symbol may be declared several times, each declaration carrying the `Mago\AvailableSince` /
/// `Mago\AvailableUntil` range of PHP versions it describes. For a given version, the declaration
/// whose range contains the version is the symbol; every other declaration of the same symbol is
/// skipped. When no declaration of a symbol contains the version, all of them are kept, so the
/// symbol stays known as unavailable on that version.
#[derive(Debug, Default)]
pub struct DeclarationSelection {
    skipped: HashSet<Span>,
    overlaps: Vec<DeclarationOverlap>,
}

/// Two or more declarations of one symbol whose version ranges all contain the selected version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationOverlap {
    pub key: String,
    pub spans: Vec<Span>,
}

/// One program to select declarations from.
pub struct SelectionInput<'ctx, 'arena, A> {
    pub arena: &'arena A,
    pub file: &'ctx File,
    pub program: &'arena Program<'arena>,
    pub resolved_names: &'ctx ResolvedNames<'arena>,
}

impl DeclarationSelection {
    /// Selects, for `version`, one declaration per symbol across all `inputs`.
    #[must_use]
    pub fn select<A>(inputs: &[SelectionInput<'_, '_, A>], version: PHPVersion) -> Self
    where
        A: Arena,
    {
        let mut top_level = Vec::new();
        for (index, input) in inputs.iter().enumerate() {
            let context = Context::new(input.arena, input.file, input.program, input.resolved_names, version);
            collect_statements(input.program.statements.iter(), &context, version, index, &mut top_level);
        }

        let mut selection = DeclarationSelection::default();
        let kept = selection.decide(&top_level, str::to_owned);

        for candidate in kept {
            let Some((class_key, members)) = &candidate.members else {
                continue;
            };

            let input = &inputs[candidate.input];
            let context = Context::new(input.arena, input.file, input.program, input.resolved_names, version);
            let member_candidates = collect_members(members, &context, version, candidate.input);
            selection.decide(&member_candidates, |key| format!("{class_key}::{key}"));
        }

        selection
    }

    /// Returns `true` when a scan must ignore the declaration at `span`.
    #[inline]
    #[must_use]
    pub fn is_skipped(&self, span: Span) -> bool {
        self.skipped.contains(&span)
    }

    /// The keys claimed by more than one declaration for the selected version.
    #[must_use]
    pub fn overlaps(&self) -> &[DeclarationOverlap] {
        &self.overlaps
    }

    fn decide<'candidates, 'arena>(
        &mut self,
        candidates: &'candidates [Candidate<'arena>],
        qualify: impl Fn(&str) -> String,
    ) -> Vec<&'candidates Candidate<'arena>> {
        let mut by_key: HashMap<&str, (usize, Vec<Span>)> = HashMap::new();
        for candidate in candidates {
            for key in &candidate.keys {
                let entry = by_key.entry(key.as_str()).or_default();
                if candidate.in_range {
                    entry.0 += 1;
                    entry.1.push(candidate.span);
                }
            }
        }

        let mut overlapping: Vec<(&str, Vec<Span>)> =
            by_key.iter().filter(|(_, (count, _))| *count > 1).map(|(key, (_, spans))| (*key, spans.clone())).collect();
        overlapping.sort_unstable_by(|a, b| a.0.cmp(b.0));
        self.overlaps
            .extend(overlapping.into_iter().map(|(key, spans)| DeclarationOverlap { key: qualify(key), spans }));

        let mut kept = Vec::with_capacity(candidates.len());
        for candidate in candidates {
            let replaced = !candidate.in_range
                && candidate.keys.iter().all(|key| by_key.get(key.as_str()).is_some_and(|(count, _)| *count > 0));

            if replaced {
                self.skipped.insert(candidate.span);
            } else {
                kept.push(candidate);
            }
        }

        kept
    }
}

struct Candidate<'arena> {
    input: usize,
    keys: Vec<String>,
    span: Span,
    in_range: bool,
    members: Option<(String, &'arena Sequence<'arena, ClassLikeMember<'arena>>)>,
}

fn in_range<'arena, A>(
    attribute_lists: &'arena Sequence<'arena, AttributeList<'arena>>,
    context: &Context<'_, 'arena, A>,
    version: PHPVersion,
) -> bool
where
    A: Arena,
{
    evaluate_version_attributes(attribute_lists, context, version).is_available(version)
}

fn collect_statements<'arena, A>(
    statements: impl Iterator<Item = &'arena Statement<'arena>>,
    context: &Context<'_, 'arena, A>,
    version: PHPVersion,
    input: usize,
    candidates: &mut Vec<Candidate<'arena>>,
) where
    A: Arena,
{
    for statement in statements {
        let mut class_like = |attribute_lists: &'arena Sequence<'arena, AttributeList<'arena>>,
                              name: &LocalIdentifier<'arena>,
                              members: &'arena Sequence<'arena, ClassLikeMember<'arena>>,
                              span: Span| {
            let key = format!("class-like:{}", lowercase(context.resolved_names.get(name)));
            candidates.push(Candidate {
                input,
                keys: vec![key.clone()],
                span,
                in_range: in_range(attribute_lists, context, version),
                members: Some((key, members)),
            });
        };

        match statement {
            Statement::Namespace(namespace) => {
                collect_statements(namespace.statements().iter(), context, version, input, candidates);
            }
            Statement::Block(block) => {
                collect_statements(block.statements.iter(), context, version, input, candidates);
            }
            Statement::Class(class) => {
                class_like(&class.attribute_lists, &class.name, &class.members, class.span());
            }
            Statement::Interface(interface) => {
                class_like(&interface.attribute_lists, &interface.name, &interface.members, interface.span());
            }
            Statement::Trait(r#trait) => {
                class_like(&r#trait.attribute_lists, &r#trait.name, &r#trait.members, r#trait.span());
            }
            Statement::Enum(r#enum) => {
                class_like(&r#enum.attribute_lists, &r#enum.name, &r#enum.members, r#enum.span());
            }
            Statement::Function(function) => {
                candidates.push(Candidate {
                    input,
                    keys: vec![format!("function:{}", lowercase(context.resolved_names.get(&function.name)))],
                    span: function.span(),
                    in_range: in_range(&function.attribute_lists, context, version),
                    members: None,
                });
            }
            Statement::Constant(constant) => {
                candidates.push(Candidate {
                    input,
                    keys: constant
                        .items
                        .iter()
                        .map(|item| format!("constant:{}", constant_key(context.resolved_names.get(&item.name))))
                        .collect(),
                    span: constant.span(),
                    in_range: in_range(&constant.attribute_lists, context, version),
                    members: None,
                });
            }
            Statement::Expression(expression) => {
                if let Some(name) = defined_constant_name(expression.expression) {
                    candidates.push(Candidate {
                        input,
                        keys: vec![format!("constant:{}", constant_key(name))],
                        span: expression.span(),
                        in_range: true,
                        members: None,
                    });
                }
            }
            _ => {}
        }
    }
}

fn collect_members<'arena, A>(
    members: &'arena Sequence<'arena, ClassLikeMember<'arena>>,
    context: &Context<'_, 'arena, A>,
    version: PHPVersion,
    input: usize,
) -> Vec<Candidate<'arena>>
where
    A: Arena,
{
    let mut candidates = Vec::new();
    for member in members {
        let (keys, attribute_lists, span) = match member {
            ClassLikeMember::Method(method) => {
                (vec![format!("method:{}", lowercase(method.name.value))], &method.attribute_lists, method.span())
            }
            ClassLikeMember::Constant(constant) => (
                constant
                    .items
                    .iter()
                    .map(|item| format!("constant:{}", String::from_utf8_lossy(item.name.value)))
                    .collect(),
                &constant.attribute_lists,
                constant.span(),
            ),
            ClassLikeMember::EnumCase(enum_case) => {
                let name = match &enum_case.item {
                    EnumCaseItem::Unit(item) => item.name.value,
                    EnumCaseItem::Backed(item) => item.name.value,
                };

                (
                    vec![format!("constant:{}", String::from_utf8_lossy(name))],
                    &enum_case.attribute_lists,
                    enum_case.span(),
                )
            }
            ClassLikeMember::Property(property) => {
                let attribute_lists = match property {
                    Property::Plain(plain) => &plain.attribute_lists,
                    Property::Hooked(hooked) => &hooked.attribute_lists,
                };

                (
                    property
                        .variables()
                        .iter()
                        .map(|variable| format!("property:{}", String::from_utf8_lossy(variable.name)))
                        .collect(),
                    attribute_lists,
                    property.span(),
                )
            }
            ClassLikeMember::TraitUse(_) => continue,
        };

        candidates.push(Candidate {
            input,
            keys,
            span,
            in_range: in_range(attribute_lists, context, version),
            members: None,
        });
    }

    candidates
}

fn lowercase(name: &[u8]) -> String {
    String::from_utf8_lossy(name.strip_prefix(b"\\").unwrap_or(name)).to_ascii_lowercase()
}

/// Constant names are case-sensitive, their namespace is not.
fn constant_key(name: &[u8]) -> String {
    let name = name.strip_prefix(b"\\").unwrap_or(name);
    match name.iter().rposition(|byte| *byte == b'\\') {
        Some(separator) => format!(
            "{}{}",
            String::from_utf8_lossy(&name[..=separator]).to_ascii_lowercase(),
            String::from_utf8_lossy(&name[separator + 1..])
        ),
        None => String::from_utf8_lossy(name).into_owned(),
    }
}

fn defined_constant_name<'arena>(expression: &'arena Expression<'arena>) -> Option<&'arena [u8]> {
    let Expression::Call(Call::Function(call)) = expression else {
        return None;
    };

    let Expression::Identifier(identifier) = call.function else {
        return None;
    };

    let name = identifier.value();
    if !name.strip_prefix(b"\\").unwrap_or(name).eq_ignore_ascii_case(b"define") {
        return None;
    }

    let [first, second] = call.argument_list.arguments.as_slice() else {
        return None;
    };

    let name_argument = match first {
        Argument::Named(named) if named.name.value == b"value" => second,
        _ => first,
    };

    match name_argument.value() {
        Expression::Literal(Literal::String(string)) => string.value,
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use mago_allocator::LocalArena;
    use mago_database::file::File;
    use mago_names::resolver::NameResolver;
    use mago_php_version::PHPVersion;
    use mago_syntax::parser::parse_file;

    use super::DeclarationSelection;
    use super::SelectionInput;
    use crate::metadata::CodebaseMetadata;
    use crate::scanner::scan_program_with_selection;

    const VERSIONED: &str = r"<?php

#[Mago\AvailableUntil(80399)]
function versioned(int $a): int {}

#[Mago\AvailableSince(80400)]
function versioned(int $a, int $b = 0): int {}

#[Mago\AvailableSince(80400)]
function introduced(): void {}

final class Box
{
    #[Mago\AvailableUntil(80399)]
    public const SIZE = 1;

    #[Mago\AvailableSince(80400)]
    public const int SIZE = 2;

    #[Mago\AvailableUntil(80399)]
    public function open(): bool {}

    #[Mago\AvailableSince(80400)]
    public function open(string $mode = 'r'): bool {}
}
";

    const OVERLAPPING: &str = r"<?php

#[Mago\AvailableSince(80200)]
function clash(): void {}

#[Mago\AvailableSince(80300)]
function clash(int $a): void {}
";

    fn scan(source: &'static str, version: PHPVersion) -> (CodebaseMetadata, Vec<String>) {
        let file = File::ephemeral(Cow::Borrowed(b"stubs.php"), Cow::Borrowed(source.as_bytes()));
        let arena = LocalArena::new();
        let program = parse_file(&arena, &file);
        assert!(!program.has_errors(), "fixture did not parse: {:?}", program.errors);
        let names = NameResolver::new(&arena).resolve(program);

        let selection = DeclarationSelection::select(
            &[SelectionInput { arena: &arena, file: &file, program, resolved_names: &names }],
            version,
        );
        let overlaps = selection.overlaps().iter().map(|overlap| overlap.key.clone()).collect();
        let codebase = scan_program_with_selection(&arena, &file, program, &names, version, Some(&selection));

        (codebase, overlaps)
    }

    fn parameter_count(codebase: &CodebaseMetadata, function: &[u8]) -> Option<usize> {
        codebase.get_function(function).map(|function| function.parameters.len())
    }

    #[test]
    fn keeps_the_declaration_whose_range_holds_the_version() {
        let (php83, overlaps) = scan(VERSIONED, PHPVersion::PHP83);
        assert!(overlaps.is_empty());
        assert_eq!(parameter_count(&php83, b"versioned"), Some(1));
        assert_eq!(php83.get_method(b"Box", b"open").map(|method| method.parameters.len()), Some(0));
        assert!(php83.get_class_constant(b"Box", b"SIZE").is_some_and(|constant| constant.type_declaration.is_none()));

        let (php84, overlaps) = scan(VERSIONED, PHPVersion::PHP84);
        assert!(overlaps.is_empty());
        assert_eq!(parameter_count(&php84, b"versioned"), Some(2));
        assert_eq!(php84.get_method(b"Box", b"open").map(|method| method.parameters.len()), Some(1));
        assert!(php84.get_class_constant(b"Box", b"SIZE").is_some_and(|constant| constant.type_declaration.is_some()));
    }

    #[test]
    fn keeps_a_symbol_that_no_range_holds() {
        let (php83, _) = scan(VERSIONED, PHPVersion::PHP83);

        assert_eq!(parameter_count(&php83, b"introduced"), Some(0));
    }

    #[test]
    fn reports_declarations_that_claim_one_version() {
        let (php82, overlaps) = scan(OVERLAPPING, PHPVersion::PHP82);
        assert!(overlaps.is_empty());
        assert_eq!(parameter_count(&php82, b"clash"), Some(0));

        let (_, overlaps) = scan(OVERLAPPING, PHPVersion::PHP84);
        assert_eq!(overlaps, vec![String::from("function:clash")]);
    }
}
