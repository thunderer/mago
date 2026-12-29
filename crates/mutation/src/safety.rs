//! Tests that are not safe in parallel, and the files that the tests leave in the project.

use std::collections::BTreeSet;
use std::fmt::Write;
use std::path::Path;
use std::path::PathBuf;

use serde::Serialize;

use mago_mutant_runner::leftover::Leftovers;
use mago_mutant_runner::serial::SerialFiles;
use mago_mutant_runner::serial::SerialReason;

const LISTED_PATHS: usize = 10;

/// The work that keeps the tests from disturbing each other.
#[derive(Debug, Default, Eq, PartialEq, Serialize)]
pub struct SafetySummary {
    /// The test files that are not safe in parallel.
    serial_files: Vec<SerialFile>,
    /// The number of mutants that ran a test of these files.
    serial_mutants: usize,
    leftovers: LeftoverSummary,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
struct SerialFile {
    file: String,
    reason: &'static str,
    /// The directory that the tests change, or the test that failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
}

/// The changes that the tests made in the project.
#[derive(Debug, Default, Eq, PartialEq, Serialize)]
struct LeftoverSummary {
    /// The directory with the files that were moved out of the project.
    #[serde(skip_serializing_if = "Option::is_none")]
    directory: Option<PathBuf>,
    moved: Vec<String>,
    left: Vec<String>,
    missing: Vec<String>,
}

impl SafetySummary {
    #[must_use]
    pub fn new(workspace: &Path, serial_files: &SerialFiles, serial_mutants: usize, leftovers: &Leftovers) -> Self {
        let workspace = std::fs::canonicalize(workspace).unwrap_or_else(|_| workspace.to_path_buf());
        let display = |path: &Path| path.strip_prefix(&workspace).unwrap_or(path).display().to_string();
        let display_all = |paths: &BTreeSet<PathBuf>| paths.iter().map(|path| display(path)).collect();

        Self {
            serial_files: serial_files
                .iter()
                .map(|(file, reason)| {
                    let (reason, detail) = match reason {
                        SerialReason::WritesFiles { directory } => ("writes-files", Some(display(directory))),
                        SerialReason::FailsInParallel { test } => ("fails-in-parallel", Some(test.clone())),
                        SerialReason::NotChecked => ("not-checked", None),
                        SerialReason::Depends => ("depends", None),
                    };

                    SerialFile { file: display(file), reason, detail }
                })
                .collect(),
            serial_mutants,
            leftovers: LeftoverSummary {
                directory: leftovers.directory.clone(),
                moved: display_all(&leftovers.moved),
                left: display_all(&leftovers.left),
                missing: display_all(&leftovers.missing),
            },
        }
    }

    /// Warns about the changes that the tests made in the project.
    pub fn report_leftovers(&self) {
        let LeftoverSummary { directory, moved, left, missing } = &self.leftovers;
        if let Some(directory) = directory {
            tracing::warn!(
                "Tests left files in the project. They are now in `{}`: {}",
                directory.display(),
                list(moved)
            );
        }

        if !left.is_empty() {
            tracing::warn!("The project has new files since the tests started: {}", list(left));
        }

        if !missing.is_empty() {
            tracing::warn!("The project has fewer files since the tests started: {}", list(missing));
        }
    }
}

fn list(paths: &[String]) -> String {
    let mut text = paths.iter().take(LISTED_PATHS).map(|path| format!("`{path}`")).collect::<Vec<_>>().join(", ");
    if paths.len() > LISTED_PATHS {
        let _ = write!(text, ", and {} more", paths.len() - LISTED_PATHS);
    }

    text.push('.');

    text
}

impl std::fmt::Display for SafetySummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if !self.serial_files.is_empty() {
            writeln!(
                f,
                "Test files that are not safe in parallel: {} ({} mutants)",
                self.serial_files.len(),
                self.serial_mutants
            )?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn safety_summary_has_paths_in_the_workspace() {
        let file = |name: &str| PathBuf::from("/nowhere/tests").join(name);
        let serial_files = SerialFiles::from([
            (file("A.php"), SerialReason::WritesFiles { directory: PathBuf::from("/nowhere/tests/cache") }),
            (file("B.php"), SerialReason::FailsInParallel { test: "B::a".to_string() }),
        ]);
        let leftovers = Leftovers { left: BTreeSet::from([file("x")]), ..Leftovers::default() };
        let summary = SafetySummary::new(Path::new("/nowhere"), &serial_files, 0, &leftovers);

        assert_eq!(
            summary.serial_files,
            [
                SerialFile {
                    file: "tests/A.php".to_string(),
                    reason: "writes-files",
                    detail: Some("tests/cache".to_string()),
                },
                SerialFile {
                    file: "tests/B.php".to_string(),
                    reason: "fails-in-parallel",
                    detail: Some("B::a".to_string()),
                },
            ]
        );
        assert_eq!(summary.leftovers.left, ["tests/x"]);
        assert_eq!(summary.to_string(), "Test files that are not safe in parallel: 2 (0 mutants)\n");
    }

    #[test]
    fn leftover_list_is_short() {
        let paths: Vec<String> = (0..12).map(|number| number.to_string()).collect();

        assert_eq!(list(&paths[..2]), "`0`, `1`.");
        assert!(list(&paths).ends_with("`9`, and 2 more."));
    }
}
