use mago_orchestrator::OrchestratorError;

/// Errors that can occur when mutants are tested or reported.
#[derive(Debug)]
pub enum MutationError {
    /// An option, a setting, or a file has a value that is not valid, or the tests cannot run.
    Invalid(String),
    /// A result cannot be written as JSON.
    Json(serde_json::Error),
    /// The static judge failed.
    Orchestrator(OrchestratorError),
}

impl std::fmt::Display for MutationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(message) => f.write_str(message),
            Self::Json(error) => write!(f, "Failed to write JSON: {error}"),
            Self::Orchestrator(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for MutationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::Orchestrator(error) => Some(error),
            Self::Invalid(_) => None,
        }
    }
}

impl From<serde_json::Error> for MutationError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

impl From<OrchestratorError> for MutationError {
    fn from(error: OrchestratorError) -> Self {
        Self::Orchestrator(error)
    }
}
