//! The project as the static judge sees it.

use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;

use clap::ColorChoice;

use mago_analyzer::external::ExternalAnalyzerHandle;
use mago_mutant_judge::host::AnalyzerSettings;
use mago_mutant_judge::host::JudgeSettings;
use mago_mutant_judge::host::ProjectHost;
use mago_orchestrator::Orchestrator;
use mago_prelude::Prelude;
use mago_reporting::baseline::Baseline;

use crate::baseline::unserialize_baseline;
use crate::config::Configuration;
use crate::extensions::start_external_analyzer;
use crate::prelude;
use crate::utils::create_orchestrator;

/// The configuration, the colors, and the paths of the command line.
#[derive(Debug, Clone, Copy)]
pub struct CommandHost<'a> {
    pub configuration: &'a Configuration,
    pub color_choice: ColorChoice,
    pub paths: &'a [PathBuf],
}

impl<'a> CommandHost<'a> {
    pub fn get_settings(&self) -> JudgeSettings<'a> {
        let Configuration { source, analyzer, php_version, .. } = self.configuration;

        JudgeSettings {
            workspace: &source.workspace,
            php_version: *php_version,
            glob: source.glob.to_database_settings(),
            analyzer: AnalyzerSettings {
                excludes: &analyzer.excludes,
                minimum_fail_level: analyzer.minimum_fail_level,
                ignore: &analyzer.ignore,
            },
        }
    }
}

impl ProjectHost for CommandHost<'_> {
    fn create_orchestrator(&self) -> Orchestrator<'_> {
        let mut orchestrator = create_orchestrator(self.configuration, self.color_choice, false, false, false);
        orchestrator.config.paths.extend(self.paths.iter().map(|path| path.to_string_lossy().into_owned()));

        orchestrator
    }

    fn load_prelude(&self) -> Prelude {
        prelude::load()
    }

    fn start_external_analyzer(&self) -> Option<Arc<ExternalAnalyzerHandle>> {
        let Configuration { extension_hosts, analyzer, php_version, threads, .. } = self.configuration;

        start_external_analyzer(
            extension_hosts,
            *php_version,
            analyzer.strict_arithmetic,
            *threads,
            &analyzer.plugins,
            analyzer.disable_default_plugins,
        )
    }

    fn has_analyzer_extensions(&self) -> bool {
        self.configuration.extension_hosts.values().any(|host| host.enabled)
    }

    fn read_baseline(&self) -> Option<Baseline> {
        read_baseline(self.configuration.analyzer.baseline.as_deref())
    }
}

/// Reads a configured baseline as the commands do: a file that is missing or invalid gives a message and no baseline.
fn read_baseline(path: Option<&Path>) -> Option<Baseline> {
    let path = path?;
    if !path.exists() {
        tracing::warn!("Baseline file `{}` does not exist.", path.display());

        return None;
    }

    match unserialize_baseline(path) {
        Ok((baseline, _)) => Some(baseline),
        Err(error) => {
            tracing::error!("Failed to read baseline file at `{}`: {}", path.display(), error);

            None
        }
    }
}
