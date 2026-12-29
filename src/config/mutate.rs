use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;

use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

use mago_mutant_runner::discovery::TestSettings;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct MutateConfiguration {
    /// A list of patterns to exclude from mutation.
    pub excludes: Vec<String>,

    /// Settings for single mutators, by the code of the mutator, such as `"flip-boolean"`.
    ///
    /// The mutators that are not in this table run.
    pub mutators: BTreeMap<String, MutatorConfiguration>,

    /// Check each mutant with the analyzer before the tests, with the configuration of the `[analyzer]` section.
    pub analyzer: bool,

    /// The PHPUnit script, absolute or relative to the workspace.
    pub phpunit: PathBuf,

    /// The PHPUnit configuration file or its directory, absolute or relative to the workspace.
    ///
    /// Defaults to `phpunit.xml`, `phpunit.dist.xml`, or `phpunit.xml.dist` in the workspace.
    pub phpunit_config: Option<PathBuf>,

    /// The lowest mutation coverage with which the command succeeds, in percent.
    ///
    /// The mutation coverage is the share of the detected mutants in all mutants.
    ///
    /// Can be overridden by the `--min-mutation-coverage` CLI flag.
    pub min_mutation_coverage: Option<f64>,
}

/// The settings of a single mutator.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct MutatorConfiguration {
    /// Enable or disable the mutator.
    pub enabled: bool,
}

impl Default for MutateConfiguration {
    fn default() -> Self {
        Self {
            excludes: Vec::new(),
            mutators: BTreeMap::new(),
            analyzer: true,
            phpunit: PathBuf::from("vendor/bin/phpunit"),
            phpunit_config: None,
            min_mutation_coverage: None,
        }
    }
}

impl MutateConfiguration {
    /// Returns the code of each configured mutator, and whether it is enabled.
    #[must_use]
    pub fn get_mutators(&self) -> Vec<(&str, bool)> {
        self.mutators.iter().map(|(code, mutator)| (code.as_str(), mutator.enabled)).collect()
    }

    /// Returns the way to run the test suite in `workspace`.
    #[must_use]
    pub fn to_test_settings(&self, workspace: &Path) -> TestSettings {
        TestSettings {
            phpunit: self.phpunit.clone(),
            configuration: self.phpunit_config.clone(),
            directory: workspace.to_path_buf(),
        }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn rejects_unknown_keys_and_values() {
        assert!(toml::from_str::<MutateConfiguration>("mutator = {}").is_err());
        assert!(toml::from_str::<MutateConfiguration>("mutators = { flip-boolean = true }").is_err());
        assert!(toml::from_str::<MutateConfiguration>("mutators = { flip-boolean = {} }").is_err());
        assert!(
            toml::from_str::<MutateConfiguration>("mutators = { flip-boolean = { enabled = true, level = 1 } }")
                .is_err()
        );

        let configuration: MutateConfiguration =
            toml::from_str("mutators = { flip-boolean = { enabled = false } }").unwrap();
        assert_eq!(configuration.get_mutators(), [("flip-boolean", false)]);
    }
}
