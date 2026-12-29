use std::borrow::Cow;

use mago_allocator::LocalArena;
use mago_database::file::File;
use mago_names::ResolvedNames;
use mago_names::resolver::NameResolver;
use mago_php_version::PHPVersion;
use mago_reporting::Level;
use mago_semantics::SemanticsChecker;
use mago_span::Position;
use mago_span::Span;
use mago_syntax::cst::Program;
use mago_syntax::parser::parse_file_with_settings;
use mago_syntax::settings::ParserSettings;
use mago_text_edit::ApplyResult;
use mago_text_edit::TextEdit;
use mago_text_edit::TextEditor;

/// The reason why a proposal is not a mutant.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum Rejection {
    /// The edits do not apply, do not change the source, or make a source that does not parse.
    Syntax,
    /// The mutated source has a semantic error that the original source does not have.
    Semantics,
}

/// Checks that proposals make different, valid programs.
pub(crate) struct Validator<'ctx, 'arena> {
    source_file: &'ctx File,
    program: &'ctx Program<'arena>,
    resolved_names: &'ctx ResolvedNames<'arena>,
    parser_settings: ParserSettings,
    checker: SemanticsChecker,
    arena: LocalArena,
    original_errors: Option<Vec<String>>,
}

impl<'ctx, 'arena> Validator<'ctx, 'arena> {
    pub(crate) fn new(
        php_version: PHPVersion,
        parser_settings: ParserSettings,
        source_file: &'ctx File,
        program: &'ctx Program<'arena>,
        resolved_names: &'ctx ResolvedNames<'arena>,
    ) -> Self {
        Self {
            source_file,
            program,
            resolved_names,
            parser_settings,
            checker: SemanticsChecker::new(php_version),
            arena: LocalArena::new(),
            original_errors: None,
        }
    }

    /// Applies the edits, and returns the range they cover with its new text if the result is a different, valid program.
    pub(crate) fn validate(&mut self, edits: &[TextEdit]) -> Result<(Span, Vec<u8>), Rejection> {
        let source = self.source_file.contents.as_ref();
        let start = edits.iter().map(|edit| edit.range.start).min().ok_or(Rejection::Syntax)?;
        let end = edits.iter().map(|edit| edit.range.end).max().ok_or(Rejection::Syntax)?;

        let mut editor = TextEditor::new(source);
        if editor.apply_batch(edits.to_vec(), None::<fn(&[u8]) -> bool>) != ApplyResult::Applied {
            return Err(Rejection::Syntax);
        }

        let mutated = editor.finish();
        if mutated == source {
            return Err(Rejection::Syntax);
        }

        self.arena.reset();
        let mutated_file = File::ephemeral(self.source_file.name.clone(), Cow::Owned(mutated));
        let program = parse_file_with_settings(&self.arena, &mutated_file, self.parser_settings);
        if program.has_errors() {
            return Err(Rejection::Syntax);
        }

        let resolved_names = NameResolver::new(&self.arena).resolve(program);
        let errors = get_errors(self.checker, &mutated_file, program, &resolved_names);
        if !errors.is_empty() && self.has_new_error(errors) {
            return Err(Rejection::Semantics);
        }

        let mutated = mutated_file.contents.as_ref();
        let suffix = source.len() - end as usize;
        let replacement = mutated[start as usize..mutated.len() - suffix].to_vec();

        Ok((Span::new(self.source_file.id, Position::new(start), Position::new(end)), replacement))
    }

    fn has_new_error(&mut self, errors: Vec<String>) -> bool {
        let mut known = self
            .original_errors
            .get_or_insert_with(|| get_errors(self.checker, self.source_file, self.program, self.resolved_names))
            .clone();

        errors.into_iter().any(|error| match known.iter().position(|candidate| *candidate == error) {
            Some(index) => {
                known.swap_remove(index);

                false
            }
            None => true,
        })
    }
}

fn get_errors<'arena>(
    checker: SemanticsChecker,
    source_file: &File,
    program: &Program<'arena>,
    resolved_names: &ResolvedNames<'arena>,
) -> Vec<String> {
    checker
        .check(source_file, program, resolved_names)
        .iter()
        .filter(|issue| issue.level == Level::Error)
        .map(|issue| issue.message.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use mago_allocator::LocalArena;
    use mago_database::file::File;
    use mago_names::resolver::NameResolver;
    use mago_php_version::PHPVersion;
    use mago_syntax::parser::parse_file_with_settings;
    use mago_syntax::settings::LexerSettings;
    use mago_syntax::settings::ParserSettings;
    use mago_text_edit::TextEdit;
    use mago_text_edit::TextRange;
    use pretty_assertions::assert_eq;

    use crate::validator::Rejection;
    use crate::validator::Validator;

    fn validate_with(
        php_version: PHPVersion,
        settings: ParserSettings,
        code: &'static str,
        from: &str,
        to: &str,
    ) -> Result<String, Rejection> {
        let arena = LocalArena::new();
        let file = File::ephemeral(Cow::Borrowed(b"test.php"), Cow::Borrowed(code.as_bytes()));
        let program = parse_file_with_settings(&arena, &file, settings);
        let resolved_names = NameResolver::new(&arena).resolve(program);

        let edits: Vec<TextEdit> = code
            .match_indices(from)
            .map(|(start, text)| TextEdit::replace(TextRange::new(start as u32, (start + text.len()) as u32), to))
            .collect();

        Validator::new(php_version, settings, &file, program, &resolved_names)
            .validate(&edits)
            .map(|(_, replacement)| String::from_utf8_lossy(&replacement).into_owned())
    }

    fn validate(code: &'static str, from: &str, to: &str) -> Result<String, Rejection> {
        validate_with(PHPVersion::LATEST, ParserSettings::default(), code, from, to)
    }

    #[test]
    fn accepts_a_valid_change() {
        assert_eq!(validate("<?php $a + $b;", "+", "-"), Ok("-".to_string()));
    }

    #[test]
    fn rejects_a_change_that_does_not_parse_or_does_nothing() {
        assert_eq!(validate("<?php $a + $b;", "+", "+ *"), Err(Rejection::Syntax));
        assert_eq!(validate("<?php $a + $b;", "+", "+"), Err(Rejection::Syntax));
        assert_eq!(validate("<?php $a + $b;", "-", "+"), Err(Rejection::Syntax));
    }

    #[test]
    fn rejects_a_new_semantic_error() {
        assert_eq!(validate("<?php $a ? 1 : (($b) ? 2 : 3);", "(($b) ? 2 : 3)", "2"), Ok("2".to_string()));
        assert_eq!(validate("<?php ($a ? 1 : 2) ? 3 : 4;", "($a ? 1 : 2)", "$a ? 1 : 2"), Err(Rejection::Semantics));
    }

    #[test]
    fn accepts_a_semantic_error_that_the_original_has() {
        let code = "<?php $a ? 1 : 2 ? 3 : 4; $c + $d; ($e ? 1 : 2) ? 3 : 4;";

        assert_eq!(validate(code, "+", "-"), Ok("-".to_string()));
        assert_eq!(validate(code, "($e ? 1 : 2)", "$e ? 1 : 2"), Err(Rejection::Semantics));
    }

    #[test]
    fn checks_the_text_of_the_mutated_source() {
        let code = "<?php $a; function f(int|string $x) {}";

        assert_eq!(
            validate(code, "$a;", "$a_longer_statement_than_the_whole_original_source_text();"),
            Ok("$a_longer_statement_than_the_whole_original_source_text();".to_string())
        );
        assert_eq!(validate(code, "string", "INT"), Err(Rejection::Semantics));
    }

    #[test]
    fn checks_against_the_php_version() {
        let validate =
            |php_version| validate_with(php_version, ParserSettings::default(), "<?php $a->b();", "->", "?->");

        assert_eq!(validate(PHPVersion::PHP74), Err(Rejection::Semantics));
        assert_eq!(validate(PHPVersion::PHP80), Ok("?->".to_string()));
    }

    #[test]
    fn parses_with_the_parser_settings() {
        let settings = ParserSettings { lexer: LexerSettings { enable_short_tags: false }, ..Default::default() };
        let code = "<?xml version=\"1.0\"?>\n<?php $a + $b;";

        assert_eq!(validate_with(PHPVersion::LATEST, settings, code, "+", "-"), Ok("-".to_string()));
        assert_eq!(validate(code, "+", "-"), Err(Rejection::Syntax));
    }
}
