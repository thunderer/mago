use std::path::PathBuf;
use std::time::Duration;

/// Errors that can occur when the runner prepares or runs the test suite.
#[derive(Debug)]
pub enum RunnerError {
    /// A file of the run directory cannot be read or written.
    File { path: PathBuf, source: std::io::Error },
    /// A process cannot be started or observed.
    Process { program: PathBuf, source: std::io::Error },
    /// A file of the run directory does not contain the expected JSON.
    Json { path: PathBuf, source: serde_json::Error },
    /// The PHPUnit version or configuration of the project cannot be found.
    Discovery(String),
    /// The PHPUnit version of the project is not supported.
    UnsupportedPhpUnit(String),
    /// The probes make a source file invalid.
    Instrumentation(String),
    /// The test suite does not finish in time.
    TimedOut { limit: Duration, output: String },
    /// The test suite fails without mutants.
    NotGreen { status: String, output: String },
    /// The test suite passes, but the probes do not report anything.
    NoReport { output: String },
}

impl std::fmt::Display for RunnerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::File { path, source } => write!(f, "Failed to access `{}`: {source}", path.display()),
            Self::Process { program, source } => write!(f, "Failed to run `{}`: {source}", program.display()),
            Self::Json { path, source } => write!(f, "Failed to process the JSON of `{}`: {source}", path.display()),
            Self::Discovery(message) => write!(f, "Failed to find the PHPUnit configuration: {message}"),
            Self::UnsupportedPhpUnit(version) => {
                write!(f, "PHPUnit {version} is not supported. Mutation testing needs PHPUnit 10 or later.")
            }
            Self::Instrumentation(file) => write!(f, "Failed to add probes to `{file}`."),
            Self::TimedOut { limit, output } => {
                write!(f, "The test suite did not finish in {} s without mutants.\n\n{output}", limit.as_secs())
            }
            Self::NotGreen { status, output } => {
                write!(f, "The test suite must pass without mutants, but it failed ({status}).\n\n{output}")
            }
            Self::NoReport { output } => {
                write!(f, "The test suite passed, but it did not report which code it reaches.\n\n{output}")
            }
        }
    }
}

impl std::error::Error for RunnerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::File { source, .. } | Self::Process { source, .. } => Some(source),
            Self::Json { source, .. } => Some(source),
            _ => None,
        }
    }
}
