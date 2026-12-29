//! Configuration of the mutators of a run.

use std::collections::BTreeSet;

use crate::mutator::AnyMutator;
use crate::registry::MutatorRegistry;

/// The error for a value of `mutate.mutators` that is not valid.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ConfigurationError {
    /// No mutator has this code.
    UnknownMutator(String),
    /// The configuration disables all mutators.
    NoMutators,
}

impl std::fmt::Display for ConfigurationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Invalid `mutate.mutators`: ")?;

        match self {
            Self::UnknownMutator(code) => write!(f, "There is no mutator with the code `{code}`."),
            Self::NoMutators => f.write_str("It disables all mutators."),
        }
    }
}

impl std::error::Error for ConfigurationError {}

/// Creates the registry of the mutators that `mutate.mutators` does not disable.
///
/// `mutators` has the code of each configured mutator, and whether it is enabled.
///
/// # Errors
///
/// Returns a [`ConfigurationError`] if a code is unknown, or if no mutator is enabled.
pub fn create_registry(mutators: &[(&str, bool)]) -> Result<MutatorRegistry, ConfigurationError> {
    let defaults = MutatorRegistry::default();
    let mut enabled: BTreeSet<&str> = defaults.mutators().iter().map(|mutator| mutator.meta().code).collect();

    for &(name, is_enabled) in mutators {
        if !AnyMutator::ALL.iter().any(|mutator| mutator.meta().code == name) {
            return Err(ConfigurationError::UnknownMutator(name.to_string()));
        }

        if !is_enabled {
            enabled.remove(name);
        }
    }

    if enabled.is_empty() {
        return Err(ConfigurationError::NoMutators);
    }

    Ok(MutatorRegistry::build(&enabled))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    fn get_codes(registry: &MutatorRegistry) -> BTreeSet<&'static str> {
        registry.mutators().iter().map(|mutator| mutator.meta().code).collect()
    }

    #[test]
    fn mutators_run_unless_they_are_disabled() {
        let mut expected = get_codes(&MutatorRegistry::default());
        assert_eq!(get_codes(&create_registry(&[]).unwrap()), expected);

        assert!(expected.remove("remove-throw"));
        let registry = create_registry(&[("flip-boolean", true), ("remove-throw", false)]).unwrap();
        assert_eq!(get_codes(&registry), expected);
    }

    #[test]
    fn invalid_mutators_are_errors() {
        for name in ["remove-cal", "Remove-Call", "default", "regex", ""] {
            for is_enabled in [true, false] {
                assert_eq!(
                    create_registry(&[(name, is_enabled)]).unwrap_err().to_string(),
                    format!("Invalid `mutate.mutators`: There is no mutator with the code `{name}`.")
                );
            }
        }

        let disabled: Vec<_> = AnyMutator::ALL.iter().map(|mutator| (mutator.meta().code, false)).collect();
        assert_eq!(
            create_registry(&disabled).unwrap_err().to_string(),
            "Invalid `mutate.mutators`: It disables all mutators."
        );
    }
}
