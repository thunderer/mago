use std::borrow::Cow;
use std::sync::Arc;

use rayon::iter::IntoParallelIterator;
use rayon::iter::ParallelIterator;

use mago_allocator::LocalArena;
use mago_database::file::File;
use mago_names::resolver::NameResolver;
use mago_php_version::PHPVersion;
use mago_syntax::parser::parse_file_with_settings;
use mago_syntax::settings::ParserSettings;
use mago_text_edit::TextEditor;

use crate::facts::Facts;
use crate::facts::NoFacts;
use crate::generator::GenerationResult;
use crate::generator::generate_with_facts;
use crate::mutant::Mutant;
use crate::registry::MutatorRegistry;

/// A source file with its mutants.
#[derive(Debug)]
pub struct MutatedFile {
    pub file: Arc<File>,
    pub has_errors: bool,
    pub result: GenerationResult,
}

impl Mutant {
    /// Applies the mutant to the file that it changes.
    #[must_use]
    pub fn apply(&self, file: &File) -> File {
        let mut editor = TextEditor::new(&file.contents);
        editor.apply_batch(self.edits.clone(), None::<fn(&[u8]) -> bool>);

        File::new(file.name.clone(), file.file_type, file.path.clone(), Cow::Owned(editor.finish()))
    }
}

/// Generates the mutants of the files in parallel, and calls `on_file` after each file.
pub fn generate_all(
    files: Vec<Arc<File>>,
    registry: &MutatorRegistry,
    php_version: PHPVersion,
    parser_settings: ParserSettings,
    on_file: impl Fn() + Sync,
) -> Vec<MutatedFile> {
    generate_all_with_facts(files, registry, php_version, parser_settings, &NoFacts, on_file)
}

/// Generates the mutants of the files, as [`generate_all`] does, with the facts that their project knows about them.
pub fn generate_all_with_facts(
    files: Vec<Arc<File>>,
    registry: &MutatorRegistry,
    php_version: PHPVersion,
    parser_settings: ParserSettings,
    facts: &dyn Facts,
    on_file: impl Fn() + Sync,
) -> Vec<MutatedFile> {
    files
        .into_par_iter()
        .map_init(LocalArena::new, |arena, file| {
            let program = parse_file_with_settings(arena, &file, parser_settings);
            let resolved_names = NameResolver::new(arena).resolve(program);
            let result =
                generate_with_facts(registry, php_version, parser_settings, &file, program, &resolved_names, facts);
            let has_errors = program.has_errors();

            arena.reset();
            on_file();

            MutatedFile { file, has_errors, result }
        })
        .collect()
}
