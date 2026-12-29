use std::collections::BTreeSet;

use mago_syntax::cst::NodeKind;

use crate::mutator::AnyMutator;

/// The enabled mutators, indexed by the kinds of nodes they target.
#[derive(Debug, Clone)]
pub struct MutatorRegistry {
    mutators: Vec<AnyMutator>,
    uses_facts: Vec<bool>,
    by_kind: Vec<Box<[usize]>>,
}

impl MutatorRegistry {
    /// Builds a new `MutatorRegistry` of the mutators with the given codes.
    #[must_use]
    pub fn build(enabled: &BTreeSet<&str>) -> Self {
        let mutators: Vec<AnyMutator> =
            AnyMutator::ALL.iter().copied().filter(|mutator| enabled.contains(mutator.meta().code)).collect();

        let uses_facts = mutators.iter().map(|mutator| mutator.meta().needs_facts).collect();

        let mut by_kind: Vec<Vec<usize>> = vec![Vec::new(); u8::MAX as usize + 1];
        for (index, mutator) in mutators.iter().enumerate() {
            for &kind in mutator.targets() {
                by_kind[kind as usize].push(index);
            }
        }

        Self { mutators, uses_facts, by_kind: by_kind.into_iter().map(Vec::into_boxed_slice).collect() }
    }

    #[inline]
    #[must_use]
    pub fn mutators(&self) -> &[AnyMutator] {
        &self.mutators
    }

    /// Determines whether one of the mutators uses facts about the project.
    #[must_use]
    pub fn needs_facts(&self) -> bool {
        self.uses_facts.contains(&true)
    }

    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.mutators.is_empty()
    }

    #[inline]
    #[must_use]
    pub fn len(&self) -> usize {
        self.mutators.len()
    }

    /// Returns the mutators of a kind of node, and whether each of them uses facts about the project.
    #[inline]
    pub fn for_kind(&self, kind: NodeKind) -> impl Iterator<Item = (AnyMutator, bool)> + '_ {
        self.by_kind[kind as usize].iter().map(|&index| (self.mutators[index], self.uses_facts[index]))
    }
}

impl Default for MutatorRegistry {
    fn default() -> Self {
        Self::build(&AnyMutator::ALL.iter().map(|mutator| mutator.meta().code).collect())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use pretty_assertions::assert_eq;

    use crate::registry::MutatorRegistry;

    /// The mutators of a run without a configuration. A change of this list changes the scores of every project.
    const DEFAULT_MUTATORS: &[&str] = &[
        "clear-regex-matches",
        "decrement-number",
        "flip-boolean",
        "increment-number",
        "inline-finally",
        "keep-first-array-item",
        "negate-comparison",
        "negate-condition",
        "negate-instanceof",
        "negate-logical-chain",
        "negate-logical-operand",
        "negate-returned-number",
        "reduce-visibility",
        "remove-array-item",
        "remove-bitwise-not",
        "remove-call",
        "remove-cast",
        "remove-catch",
        "remove-catch-type",
        "remove-clone",
        "remove-concat-operand",
        "remove-finally",
        "remove-logical-not",
        "remove-match-arm",
        "remove-null-safe",
        "remove-regex-anchor",
        "remove-regex-flag",
        "remove-return",
        "remove-shared-case",
        "remove-spread",
        "remove-throw",
        "remove-yield-key",
        "replace-array-check-with-true",
        "replace-bcmath-function",
        "replace-double-arrow",
        "replace-equality-with-assignment",
        "replace-multibyte-function",
        "replace-returned-value-with-null",
        "shift-comparison-boundary",
        "simplify-compound-assignment",
        "skip-loop",
        "swap-arithmetic-operator",
        "swap-bitwise-operator",
        "swap-coalesce-operands",
        "swap-concat-operands",
        "swap-increment",
        "swap-logical-operator",
        "swap-loop-jump",
        "swap-rounding-function",
        "swap-spaceship-operands",
        "swap-ternary-branches",
        "unwrap-call",
        "unwrap-spread-array",
    ];

    #[test]
    fn the_default_registry_has_all_mutators() {
        let registry = MutatorRegistry::default();
        let codes: Vec<_> = registry.mutators().iter().map(|mutator| mutator.meta().code).collect();

        assert_eq!(codes, DEFAULT_MUTATORS);
    }

    #[test]
    fn only_the_given_mutators_are_selected() {
        let registry = MutatorRegistry::build(&["swap-arithmetic-operator", "flip-boolean"].into());

        assert_eq!(
            registry.mutators().iter().map(|mutator| mutator.meta().code).collect::<Vec<_>>(),
            ["flip-boolean", "swap-arithmetic-operator"]
        );
        assert!(MutatorRegistry::build(&BTreeSet::new()).is_empty());
    }

    #[test]
    fn mutators_are_indexed_by_the_kinds_they_target() {
        let registry = MutatorRegistry::default();

        for mutator in registry.mutators() {
            for &kind in mutator.targets() {
                assert!(registry.for_kind(kind).any(|(other, _)| other.meta() == mutator.meta()));
            }
        }
    }

    #[test]
    fn only_some_mutators_need_facts() {
        assert!(MutatorRegistry::default().needs_facts());
        assert!(!MutatorRegistry::build(&["swap-bitwise-operator"].into()).needs_facts());
    }
}
