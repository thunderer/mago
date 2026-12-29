use std::path::PathBuf;
use std::process::Command;

use serde::Deserialize;

use crate::error::RunnerError;
use crate::run_directory::RunDirectory;
use crate::runtime::DISCOVER_FILE;

/// The PHP binary that runs the tests, from the `PATH` variable.
pub(crate) const PHP: &str = "php";

const MINIMUM_PHPUNIT_VERSION: u32 = 10;

/// The way to run the test suite of a project.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TestSettings {
    /// The PHPUnit script, absolute or relative to `directory`.
    pub phpunit: PathBuf,
    /// The PHPUnit configuration file, or its directory. PHPUnit's default files in `directory` apply if it is absent.
    pub configuration: Option<PathBuf>,
    /// The directory where PHPUnit runs.
    pub directory: PathBuf,
}

/// The PHPUnit installation and configuration of a project.
#[derive(Debug, Clone, Eq, PartialEq, Deserialize)]
pub struct Discovery {
    pub phpunit_version: String,
    /// The absolute path of the configuration file.
    pub configuration: PathBuf,
    pub bootstrap: Option<PathBuf>,
    /// The files and the directories of the test suites.
    pub test_paths: Vec<PathBuf>,
}

/// Finds the PHPUnit configuration of a project, and writes a copy for the first run and one for the mutants.
///
/// # Errors
///
/// Returns an error if PHP does not start, or if there is no supported PHPUnit version or no configuration file.
pub fn discover(settings: &TestSettings, run_directory: &RunDirectory) -> Result<Discovery, RunnerError> {
    let output = create_command(settings, run_directory)
        .output()
        .map_err(|source| RunnerError::Process { program: PathBuf::from(PHP), source })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);

        return Err(RunnerError::Discovery(format!("{}{}", stdout.trim(), stderr.trim())));
    }

    let discovery: Discovery = serde_json::from_slice(&output.stdout)
        .map_err(|source| RunnerError::Json { path: run_directory.runtime_file(DISCOVER_FILE), source })?;

    if is_supported(&discovery.phpunit_version) {
        Ok(discovery)
    } else {
        Err(RunnerError::UnsupportedPhpUnit(discovery.phpunit_version))
    }
}

pub(crate) fn create_command(settings: &TestSettings, run_directory: &RunDirectory) -> Command {
    let mut command = Command::new(PHP);
    command
        .arg(run_directory.runtime_file(DISCOVER_FILE))
        .arg(&settings.phpunit)
        .arg(settings.configuration.clone().unwrap_or_default())
        .arg(run_directory.configuration_file())
        .arg(run_directory.mutant_configuration_file())
        .current_dir(&settings.directory);

    command
}

pub(crate) fn is_supported(phpunit_version: &str) -> bool {
    phpunit_version
        .split_once('.')
        .and_then(|(major, _)| major.parse::<u32>().ok())
        .is_some_and(|major| major >= MINIMUM_PHPUNIT_VERSION)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::discovery::is_supported;

    #[test]
    fn phpunit_10_and_later_are_supported() {
        for version in ["10.0.0", "11.5.2", "12.5.50", "13.1.14", "14.0-dev"] {
            assert!(is_supported(version), "{version}");
        }

        for version in ["9.6.39", "8.5", "", "10"] {
            assert!(!is_supported(version), "{version}");
        }
    }
}
