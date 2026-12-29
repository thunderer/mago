//! The list of the mutants.

use rayon::iter::IntoParallelRefIterator;
use rayon::iter::ParallelIterator;
use serde::Serialize;

use mago_bytes::BytesDisplay;
use mago_database::file::File;
use mago_mutant_judge::judge::StaticJudgement;
use mago_mutator::mutant::Mutant;
use mago_mutator::mutated_file::MutatedFile;

use crate::error::MutationError;
use crate::summary::Summary;
use crate::verdict::VerdictEntry;

#[derive(Debug, Serialize)]
struct MutantList<'mutant> {
    mutants: Vec<MutantEntry<'mutant>>,
    summary: &'mutant Summary,
}

#[derive(Debug, Serialize)]
struct MutantEntry<'mutant> {
    id: String,
    mutator: &'static str,
    file: String,
    line: u32,
    start: MutantPosition,
    symbol: Option<&'mutant str>,
    original: String,
    replacement: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    killed_by: Option<Option<&'mutant str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    verdict: Option<&'mutant VerdictEntry>,
}

/// The place where the text of a mutant starts, in the same form as the start of a span in the JSON report of the issues.
#[derive(Debug, Serialize)]
struct MutantPosition {
    offset: u32,
    line: u32,
    column: u32,
}

impl MutantPosition {
    fn new(file: &File, offset: u32) -> Self {
        Self { offset, line: file.line_number(offset) + 1, column: file.column_number(offset) + 1 }
    }
}

/// Describes each mutant on one line.
#[must_use]
pub fn render_text(mutated_files: &[MutatedFile]) -> String {
    mutated_files
        .par_iter()
        .map(|mutated_file| {
            mutated_file.result.mutants.iter().map(|mutant| render_mutant(mutated_file, mutant)).collect::<String>()
        })
        .collect()
}

fn render_mutant(mutated_file: &MutatedFile, mutant: &Mutant) -> String {
    let mut output =
        format!("{}:{} {} {}", BytesDisplay(&mutated_file.file.name), mutant.line, mutant.mutator, mutant.id);
    if let Some(symbol) = &mutant.symbol {
        output.push_str(" in ");
        output.push_str(symbol);
    }

    output.push('\n');

    output
}

/// Describes the mutants and the summary as one JSON object.
///
/// # Errors
///
/// Returns a [`MutationError`] if a value cannot be written as JSON.
pub fn render_json(
    mutated_files: &[MutatedFile],
    judgement: Option<&StaticJudgement>,
    verdicts: Option<&[Vec<VerdictEntry>]>,
    summary: &Summary,
) -> Result<String, MutationError> {
    let mutants = mutated_files
        .iter()
        .enumerate()
        .flat_map(|(index, file)| {
            get_entries(
                file,
                judgement.map(|judgement| &*judgement.kills[index]),
                verdicts.map(|verdicts| &*verdicts[index]),
            )
        })
        .collect();

    Ok(serde_json::to_string_pretty(&MutantList { mutants, summary })?)
}

fn get_entries<'mutant>(
    mutated_file: &'mutant MutatedFile,
    kills: Option<&'mutant [Option<String>]>,
    verdicts: Option<&'mutant [VerdictEntry]>,
) -> impl Iterator<Item = MutantEntry<'mutant>> {
    mutated_file.result.mutants.iter().enumerate().map(move |(index, mutant)| MutantEntry {
        id: mutant.id.to_string(),
        mutator: mutant.mutator,
        file: BytesDisplay(&mutated_file.file.name).to_string(),
        line: mutant.line,
        start: MutantPosition::new(&mutated_file.file, mutant.span.start.offset),
        symbol: mutant.symbol.as_deref(),
        original: String::from_utf8_lossy(&mutant.original).into_owned(),
        replacement: String::from_utf8_lossy(&mutant.replacement).into_owned(),
        killed_by: kills.map(|kills| kills[index].as_deref()),
        verdict: verdicts.map(|verdicts| &verdicts[index]),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::sync::Arc;

    use mago_mutator::mutated_file::generate_all;
    use mago_mutator::registry::MutatorRegistry;
    use mago_php_version::PHPVersion;
    use mago_syntax::settings::ParserSettings;
    use pretty_assertions::assert_eq;
    use serde_json::Value;
    use serde_json::json;

    use super::*;

    #[test]
    fn json_has_the_start_of_the_text_that_a_mutant_replaces() {
        let code = "<?php\n\n$a = 'é' . ($b + $c + $d);\n";
        let file = File::ephemeral(b"src/a.php".as_slice().into(), code.as_bytes().into());
        let registry = MutatorRegistry::build(&["swap-arithmetic-operator"].into());
        let files = generate_all(vec![Arc::new(file)], &registry, PHPVersion::PHP84, ParserSettings::default(), || {});
        let summary = Summary::new(&files);
        let report: Value = serde_json::from_str(&render_json(&files, None, None, &summary).unwrap()).unwrap();

        let mutants = report["mutants"].as_array().unwrap();
        let starts: Vec<_> = mutants.iter().map(|mutant| &mutant["start"]).collect();
        assert_eq!(
            starts,
            [&json!({ "offset": 23, "line": 3, "column": 17 }), &json!({ "offset": 28, "line": 3, "column": 22 })]
        );
        for mutant in mutants {
            let text = &code.as_bytes()[mutant["start"]["offset"].as_u64().unwrap() as usize..];

            assert!(text.starts_with(mutant["original"].as_str().unwrap().as_bytes()), "{mutant}");
        }
    }
}
