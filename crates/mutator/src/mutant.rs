use std::fmt::Display;
use std::fmt::Formatter;

use mago_database::file::FileId;
use mago_span::Span;
use mago_text_edit::TextEdit;
use xxhash_rust::xxh3::Xxh3;

/// The identifier of a mutant, printed as 16 hexadecimal digits.
///
/// It depends on the name of the file, the mutator, the replaced range, and the replacement.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct MutantId(u64);

/// A single change to a source file that a test suite is expected to detect.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Mutant {
    pub id: MutantId,
    /// The name of the mutator that produced this mutant.
    pub mutator: &'static str,
    pub file_id: FileId,
    /// The smallest range of the original source that covers every edit.
    pub span: Span,
    /// The edits that produce the mutated source, relative to the original source.
    pub edits: Vec<TextEdit>,
    /// The original text at `span`.
    pub original: Vec<u8>,
    /// The text that takes the place of `original`.
    pub replacement: Vec<u8>,
    /// The enclosing function, method, property hook, or closure, or `None` for top-level code.
    pub symbol: Option<String>,
    /// The 1-based line where `span` starts.
    pub line: u32,
}

impl MutantId {
    /// Computes the identifier of the mutant that replaces the text at `span` with `replacement`.
    #[must_use]
    #[allow(clippy::little_endian_bytes)]
    pub fn new(file_name: &[u8], mutator: &str, span: Span, replacement: &[u8]) -> Self {
        let mut hasher = Xxh3::new();
        for part in [file_name, mutator.as_bytes(), replacement] {
            hasher.update(&(part.len() as u64).to_le_bytes());
            hasher.update(part);
        }

        hasher.update(&span.start.offset.to_le_bytes());
        hasher.update(&span.end.offset.to_le_bytes());

        Self(hasher.digest())
    }
}

impl Display for MutantId {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:016x}", self.0)
    }
}
