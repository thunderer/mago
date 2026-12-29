//! The numbers of a run.

use serde::Serialize;

use mago_mutator::mutated_file::MutatedFile;

use crate::metrics::Thresholds;
use crate::verdict::VerdictSummary;

/// The most unknown parents that the text of the summary names.
const MAX_UNKNOWN_PARENTS: usize = 5;

#[derive(Debug, Serialize)]
pub struct Summary {
    pub files: usize,
    pub mutants: usize,
    pub dropped: DroppedMutants,
    pub ignored: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verdicts: Option<VerdictSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_time_ms: Option<u64>,
}

#[derive(Debug, Default, Serialize)]
pub struct DroppedMutants {
    pub parse: usize,
    pub semantics: usize,
    /// The visibility mutants without a decision, because a parent of their class-like is not in the project.
    #[serde(skip_serializing_if = "is_zero")]
    pub unknown_parent: usize,
    /// The names of these parents, sorted and without duplicates.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unknown_parent_names: Vec<String>,
}

impl Summary {
    #[must_use]
    pub fn new(mutated_files: &[MutatedFile]) -> Self {
        let mut summary = Self {
            files: mutated_files.len(),
            mutants: count_mutants(mutated_files),
            dropped: DroppedMutants::default(),
            ignored: 0,
            verdicts: None,
            total_time_ms: None,
        };

        for MutatedFile { result, .. } in mutated_files {
            summary.dropped.parse += result.dropped;
            summary.dropped.semantics += result.dropped_by_semantics;
            summary.ignored += result.ignored;
        }

        summary
    }
}

impl Summary {
    fn fmt_verdicts(&self, f: &mut std::fmt::Formatter<'_>, verdicts: &VerdictSummary) -> std::fmt::Result {
        writeln!(f, "\nFiles: {}", self.files)?;
        writeln!(f, "Mutants: {}", self.mutants)?;
        writeln!(f, "Dropped: {}", self.dropped)?;
        writeln!(f, "Ignored: {}", self.ignored)?;

        write!(f, "{verdicts}")?;
        writeln!(f)?;
        if let Some(safety) = &verdicts.safety {
            write!(f, "{safety}")?;
        }

        if let Some(total_time_ms) = self.total_time_ms {
            writeln!(f, "Total time: {total_time_ms} ms ({} threads)", verdicts.threads)?;
        }

        Ok(())
    }
}

impl std::fmt::Display for Summary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(verdicts) = &self.verdicts {
            return self.fmt_verdicts(f, verdicts);
        }

        writeln!(f, "\nFiles: {}", self.files)?;
        writeln!(f, "Mutants: {}", self.mutants)?;
        writeln!(f, "Dropped: {}", self.dropped)?;
        writeln!(f, "Ignored: {}", self.ignored)
    }
}

impl std::fmt::Display for DroppedMutants {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} (parse), {} (semantics)", self.parse, self.semantics)?;
        if self.unknown_parent > 0 {
            write!(f, ", {} (unknown parent)", self.unknown_parent)?;
        }

        if !self.unknown_parent_names.is_empty() {
            let names = self.unknown_parent_names.iter().take(MAX_UNKNOWN_PARENTS);
            let names = names.map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", ");
            write!(f, "\nUnknown parents: {names}")?;
            if let Some(more @ 1..) = self.unknown_parent_names.len().checked_sub(MAX_UNKNOWN_PARENTS) {
                write!(f, ", and {more} more")?;
            }

            f.write_str(". Add their paths to `includes` of `[source]`, so that Mago can decide about these mutants.")?;
        }

        Ok(())
    }
}

fn count_mutants(mutated_files: &[MutatedFile]) -> usize {
    mutated_files.iter().map(|file| file.result.mutants.len()).sum()
}

#[allow(clippy::trivially_copy_pass_by_ref)]
const fn is_zero(count: &usize) -> bool {
    *count == 0
}

/// Reports a score that is below its threshold, and checks if none is below.
pub fn passes_thresholds(thresholds: Thresholds, summary: &Summary) -> bool {
    let Some(verdicts) = summary.verdicts.as_ref().filter(|_| !thresholds.is_empty()) else {
        return true;
    };

    if verdicts.counts.total() == 0 {
        tracing::warn!("There are no mutants, so the minimum score has no effect.");

        return true;
    }

    let message = thresholds.check(verdicts.counts);
    if let Some(message) = &message {
        tracing::error!("{message}");
    }

    message.is_none()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use pretty_assertions::assert_eq;

    use crate::verdict::Verdict;
    use crate::verdict::VerdictEntry;

    use super::*;

    #[test]
    fn a_minimum_score_needs_a_mutant() {
        let passes = |verdicts: &[Vec<VerdictEntry>]| {
            let mut summary = Summary::new(&[]);
            summary.verdicts = Some(VerdictSummary::new(verdicts, 1));

            passes_thresholds(Thresholds::new(Some(1.0)).unwrap(), &summary)
        };

        assert!(!passes(&[vec![VerdictEntry::new(Verdict::NotCovered); 2]]));
        assert!(passes(&[]));
    }

    #[test]
    fn summary_names_the_unknown_parents() {
        let print = |count: usize| {
            let mut summary = Summary::new(&[]);
            summary.dropped.unknown_parent = 2 * count;
            summary.dropped.unknown_parent_names = (1..=count).map(|number| format!("App\\P{number}")).collect();
            let json = serde_json::to_value(&summary).unwrap()["dropped"].clone();
            let list = summary.to_string();
            summary.verdicts = Some(VerdictSummary::new(&[vec![]], 1));

            (json, [list, summary.to_string()])
        };

        let (json, texts) = print(0);
        assert_eq!(json, serde_json::json!({ "parse": 0, "semantics": 0 }));
        assert!(texts.iter().all(|text| !text.contains("nknown parent")), "{texts:?}");

        let advice = "Add their paths to `includes` of `[source]`, so that Mago can decide about these mutants.";
        for (count, names) in [
            (1, "`App\\P1`"),
            (5, "`App\\P1`, `App\\P2`, `App\\P3`, `App\\P4`, `App\\P5`"),
            (7, "`App\\P1`, `App\\P2`, `App\\P3`, `App\\P4`, `App\\P5`, and 2 more"),
        ] {
            let (json, texts) = print(count);
            let line = format!(", {} (unknown parent)\nUnknown parents: {names}. {advice}\nIgnored: 0\n", 2 * count);
            for text in texts {
                assert!(text.contains(&line), "{text}");
            }

            assert_eq!(json["unknown_parent"], 2 * count);
            assert_eq!(json["unknown_parent_names"].as_array().unwrap().len(), count);
        }
    }
}
