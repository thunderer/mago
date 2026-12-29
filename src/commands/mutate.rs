//! Mutation testing command implementation.
//!
//! This module implements the `mago mutate` command, which makes small changes, called
//! mutants, to PHP code. A test suite that still passes with a mutant does not check the
//! code that the mutant changes.
//!
//! # Mutators
//!
//! Each mutator makes one kind of change. The `[mutate.mutators]` section of `mago.toml` can disable a
//! mutator by its code, such as `swap-arithmetic-operator`.
//!
//! # Generation Process
//!
//! 1. Load the source files, without the ones in `mutate.excludes`
//! 2. Analyze the project if a selected mutator uses types, and parse each file, in parallel
//! 3. Generate the mutants, and drop those that are not valid PHP
//! 4. Drop the mutants with a method visibility that a parent class, an interface, or a trait does not allow
//! 5. Check each mutant with the analyzer, and at the same time run the tests once without mutants
//! 6. Find the tests that execute the code of each mutant
//! 7. Run these tests against each mutant that the analyzer does not kill
//! 8. Report the verdict on each mutant, and the scores
//!
//! `--dry-run` stops after step 4.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::OnceLock;
use std::time::Instant;

use clap::ColorChoice;
use clap::Parser;
use clap::ValueEnum;

use mago_database::DatabaseReader;
use mago_database::file::File;
use mago_database::file::FileType;
use mago_mutant_runner::fork_server::IS_SUPPORTED;
use mago_mutation::issues::create_issues;
use mago_mutation::list::render_json;
use mago_mutation::list::render_text;
use mago_mutation::metrics::Thresholds;
use mago_mutation::service::GenerationEvent;
use mago_mutation::service::MutationResult;
use mago_mutation::service::MutationService;
use mago_mutation::service::MutationSettings;
use mago_mutation::summary::passes_thresholds;
use mago_mutator::configuration::create_registry;
use mago_orchestrator::progress::ProgressBarTheme;
use mago_orchestrator::progress::create_progress_bar;
use mago_orchestrator::progress::remove_progress_bar;
use mago_reporting::Level;

use crate::commands::args::reporting::ReportingArgs;
use crate::commands::mutate::host::CommandHost;
use crate::commands::stdin_input;
use crate::config::Configuration;
use crate::error::Error;
use crate::utils::create_orchestrator;
use crate::utils::render_diff;

mod host;

/// The output format of the list of mutants.
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, ValueEnum)]
pub enum MutantListFormat {
    /// One line for each mutant, and a summary.
    #[default]
    Text,
    /// One JSON object with the mutants and the summary.
    Json,
}

/// Command for mutation testing.
///
/// The `mutate` command makes small changes, called mutants, to your PHP code. Each mutant
/// is a change that a good test suite detects, such as `>` in place of `>=`.
///
/// The analyzer checks the mutants. At the same time the tests run once without mutants, to find the
/// tests that reach each mutant. Then these tests run against the mutants that are left. A mutant
/// that the analyzer and the tests do not detect has survived: it shows code that the tests do not check.
///
/// The tests run with PHPUnit 10 or later, and with the `php` binary from the `PATH` variable. The `phpunit` and
/// `phpunit-config` keys of the `[mutate]` section select PHPUnit and its configuration. The files of the project do
/// not change.
///
/// Use `--dry-run` to list the mutants without running anything.
///
/// You can select the mutators in the `[mutate]` section of your `mago.toml` file, and exclude
/// code with a `@mago-ignore mutate` comment.
#[derive(Parser, Debug, Default)]
#[command(name = "mutate")]
pub struct MutateCommand {
    /// Specific files or directories to mutate instead of using configuration.
    ///
    /// When provided, these paths override the source configuration in mago.toml.
    /// You can specify individual files or entire directories to mutate. The analyzer still checks the
    /// mutants as a part of the whole project.
    #[arg()]
    pub path: Vec<PathBuf>,

    /// List the mutants without running any tests.
    #[arg(long, default_value_t = false)]
    pub dry_run: bool,

    /// The output format of the mutants.
    ///
    /// `text` lists the mutants, or reports the survived ones as issues if the tests run. `json` writes one document with
    /// all mutants, their verdicts, and the summary.
    #[arg(long, value_enum, default_value_t)]
    pub format: MutantListFormat,

    /// Fail if the mutation coverage is below this percentage.
    ///
    /// The mutation coverage is the share of the detected mutants in all mutants. This value overrides the
    /// `min-mutation-coverage` setting in the `[mutate]` section.
    #[arg(long, value_name = "PERCENT", allow_negative_numbers = true, conflicts_with = "dry_run")]
    pub min_mutation_coverage: Option<f64>,
}

impl MutateCommand {
    /// Executes the mutation testing command.
    ///
    /// # Arguments
    ///
    /// * `configuration` - The loaded configuration containing the mutators and excludes
    /// * `color_choice` - Whether to use colored output
    ///
    /// # Returns
    ///
    /// - `Ok(ExitCode::SUCCESS)` if the mutants were listed or tested
    /// - `Ok(ExitCode::FAILURE)` if the mutation coverage is below its threshold
    /// - `Err(Error)` if a mutator or a setting is invalid, loading or checking the project failed, or the tests do
    ///   not pass without mutants
    pub fn execute(self, configuration: Configuration, color_choice: ColorChoice) -> Result<ExitCode, Error> {
        let start = Instant::now();

        let registry = create_registry(&configuration.mutate.get_mutators())?;
        let thresholds = Thresholds::new(self.min_mutation_coverage.or(configuration.mutate.min_mutation_coverage))?;
        if !IS_SUPPORTED {
            tracing::info!("This platform cannot fork processes, so every mutant has its own PHP process.");
        }

        let mut orchestrator = create_orchestrator(&configuration, color_choice, false, true, false);
        orchestrator.add_exclude_patterns(configuration.mutate.excludes.iter());
        stdin_input::set_source_paths_from_paths(&mut orchestrator, &self.path);

        let mut database = orchestrator.load_database(&configuration.source.workspace, false, None, None)?;
        let mut files: Vec<Arc<File>> =
            database.read_only().files().filter(|file| file.file_type == FileType::Host).collect();
        if files.is_empty() {
            tracing::warn!("No files found to mutate.");
        }

        files.sort_unstable_by(|left, right| left.name.cmp(&right.name));

        let host = CommandHost { configuration: &configuration, color_choice, paths: &self.path };
        let settings = MutationSettings {
            judge: host.get_settings(),
            parser: configuration.parser.to_settings(),
            tests: configuration.mutate.to_test_settings(&configuration.source.workspace),
            threads: configuration.threads,
            runs_tests: !self.dry_run,
            runs_analyzer: configuration.mutate.analyzer,
        };

        let progress_bar = OnceLock::new();
        let service = MutationService::new(&host, files, registry, settings, start);
        let MutationResult { mutated_files, judgement, verdicts, summary } = service.run(|event| match event {
            GenerationEvent::Started(files) => {
                progress_bar.get_or_init(|| create_progress_bar(files, "🧬 Mutating", ProgressBarTheme::Magenta));
            }
            GenerationEvent::FileFinished => progress_bar.get().into_iter().for_each(|bar| bar.inc(1)),
            GenerationEvent::Finished => progress_bar.get().into_iter().for_each(remove_progress_bar),
        })?;

        match (self.format, &verdicts) {
            (MutantListFormat::Json, _) => {
                println!("{}", render_json(&mutated_files, judgement.as_ref(), verdicts.as_deref(), &summary)?);
            }
            (MutantListFormat::Text, None) => print!("{}{summary}", render_text(&mutated_files)),
            (MutantListFormat::Text, Some(verdicts)) => {
                let issues = create_issues(&mutated_files, verdicts, &|file, contents| {
                    render_diff(file, contents, ColorChoice::Never)
                });

                let _ = ReportingArgs::default()
                    .get_processor(color_choice, configuration.editor_url.clone(), Level::Error, false)
                    .process_issues(&orchestrator, &mut database, issues, None, false)?;
                eprint!("{summary}");
            }
        }

        Ok(if passes_thresholds(thresholds, &summary) { ExitCode::SUCCESS } else { ExitCode::FAILURE })
    }
}
