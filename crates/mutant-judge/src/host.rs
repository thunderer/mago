use std::path::Path;
use std::sync::Arc;

use mago_analyzer::external::ExternalAnalyzerHandle;
use mago_database::GlobSettings;
use mago_orchestrator::Orchestrator;
use mago_php_version::PHPVersion;
use mago_prelude::Prelude;
use mago_reporting::IgnoreEntry;
use mago_reporting::Level;
use mago_reporting::baseline::Baseline;

/// Gives the judge the parts of the project that depend on the configuration of the command.
pub trait ProjectHost {
    /// Creates an orchestrator without progress bars. Its paths are the configured ones and the ones of the command line,
    /// so that the analyzer checks every mutated file as a part of the whole project.
    fn create_orchestrator(&self) -> Orchestrator<'_>;

    /// Loads the declarations of PHP itself.
    fn load_prelude(&self) -> Prelude;

    /// Starts the analyzer extensions of the project, if there are any, and does not wait for them.
    fn start_external_analyzer(&self) -> Option<Arc<ExternalAnalyzerHandle>>;

    /// Determines whether the project has analyzer extensions, without starting them.
    fn has_analyzer_extensions(&self) -> bool;

    /// Reads the configured baseline of the analyzer, as its command does.
    fn read_baseline(&self) -> Option<Baseline>;
}

/// The settings of the project that the judge needs.
#[derive(Debug, Clone, Copy)]
pub struct JudgeSettings<'config> {
    pub workspace: &'config Path,
    pub php_version: PHPVersion,
    pub glob: GlobSettings,
    pub analyzer: AnalyzerSettings<'config>,
}

/// The settings of the analyzer that decide which issues kill a mutant.
#[derive(Debug, Clone, Copy)]
pub struct AnalyzerSettings<'config> {
    pub excludes: &'config [String],
    pub minimum_fail_level: Level,
    /// The issues that the configuration ignores.
    pub ignore: &'config [IgnoreEntry],
}
