use std::borrow::Cow;
use std::sync::Arc;

use mago_allocator::LocalArena;
use mago_php_version::PHPVersion;
use rust_embed::RustEmbed;

use mago_codex::metadata::CodebaseMetadata;
use mago_codex::populator::populate_codebase;
use mago_codex::reference::SymbolReferences;
use mago_codex::scanner::scan_program_with_selection;
use mago_codex::scanner::selection::DeclarationSelection;
use mago_codex::scanner::selection::SelectionInput;
use mago_database::DatabaseReader;
use mago_database::ReadDatabase;
use mago_database::file::File;
use mago_database::file::FileType;
use mago_names::resolver::NameResolver;
use mago_syntax::parser::parse_file;

use crate::Prelude;

#[derive(RustEmbed)]
#[folder = "$CARGO_MANIFEST_DIR/assets"]
#[prefix = "mago_prelude_"]
#[include = "*.php"]
struct PHPAssets;

pub(crate) fn build_prelude_internal(version: PHPVersion) -> Prelude {
    build_prelude_with_overlaps(version).0
}

/// Builds the prelude for `version` and lists every symbol that more than one declaration claims
/// for that version, as `key: file:line, file:line`.
pub(crate) fn build_prelude_with_overlaps(version: PHPVersion) -> (Prelude, Vec<String>) {
    let database = get_prelude_database();
    let read_db = database.read_only();
    let (mut metadata, overlaps) = get_prelude_metadata(&read_db, version);
    let mut symbol_references = SymbolReferences::default();

    #[allow(clippy::default_trait_access)]
    populate_codebase(&mut metadata, &mut symbol_references, Default::default(), Default::default());

    // The embedded prelude is immutable between analyses. Persisting its top-level symbols as
    // safe lets the runtime population pass skip already-populated built-ins while still
    // repopulating every project symbol merged into this metadata.
    let mut safe_symbols = std::mem::take(&mut metadata.safe_symbols);
    safe_symbols.extend(metadata.class_likes.keys().copied());
    safe_symbols
        .extend(metadata.function_likes.keys().filter_map(|(scope, member)| member.is_empty().then_some(*scope)));
    safe_symbols.extend(metadata.constants.keys().copied());
    metadata.safe_symbols = safe_symbols;

    (Prelude { database, metadata, symbol_references }, overlaps)
}

fn get_prelude_database() -> mago_database::Database<'static> {
    let configuration =
        mago_database::DatabaseConfiguration::new(std::path::Path::new("/"), vec![], vec![], vec![], vec![])
            .into_static();
    let mut db = mago_database::Database::new(configuration);
    for filename in PHPAssets::iter() {
        let Some(embedded) = PHPAssets::get(&filename) else { continue };

        let content = match embedded.data {
            Cow::Borrowed(slice) => {
                let Ok(string) = std::str::from_utf8(slice) else { continue };

                Cow::Borrowed(string)
            }
            Cow::Owned(vector) => {
                let Ok(string) = String::from_utf8(vector) else { continue };

                Cow::Owned(string)
            }
        };

        let name = match filename {
            Cow::Borrowed(str) => Cow::Borrowed(str.as_bytes()),
            Cow::Owned(str) => Cow::Owned(str.into_bytes()),
        };

        let content = match content {
            Cow::Borrowed(s) => Cow::Borrowed(s.as_bytes()),
            Cow::Owned(s) => Cow::Owned(s.into_bytes()),
        };

        db.add(File::new(name, FileType::Builtin, None, content));
    }

    db
}

fn get_prelude_metadata(database: &ReadDatabase, version: PHPVersion) -> (CodebaseMetadata, Vec<String>) {
    let arena = LocalArena::new();
    let files: Vec<Arc<File>> = database.files().collect();

    let mut parsed = Vec::with_capacity(files.len());
    for file in &files {
        let program = parse_file(&arena, file);
        if program.has_errors() {
            panic!(
                "Prelude file '{}' has parse errors, which is not allowed.",
                String::from_utf8_lossy(file.name.as_ref())
            );
        }

        let resolved_names = NameResolver::new(&arena).resolve(program);
        parsed.push((program, resolved_names));
    }

    let inputs: Vec<SelectionInput<'_, '_, LocalArena>> = files
        .iter()
        .zip(&parsed)
        .map(|(file, (program, resolved_names))| SelectionInput { arena: &arena, file, program, resolved_names })
        .collect();
    let selection = DeclarationSelection::select(&inputs, version);

    let mut metadata = CodebaseMetadata::default();
    for (file, (program, resolved_names)) in files.iter().zip(&parsed) {
        metadata.extend(scan_program_with_selection(&arena, file, program, resolved_names, version, Some(&selection)));
    }

    let overlaps = selection
        .overlaps()
        .iter()
        .map(|overlap| {
            let places: Vec<String> = overlap
                .spans
                .iter()
                .map(|span| match database.get(&span.file_id) {
                    Ok(file) => format!(
                        "{}:{}",
                        String::from_utf8_lossy(file.name.as_ref()).trim_start_matches("mago_prelude_"),
                        file.line_number(span.start.offset) + 1
                    ),
                    Err(_) => String::from("?"),
                })
                .collect();

            format!("{}: {}", overlap.key, places.join(", "))
        })
        .collect();

    (metadata, overlaps)
}
