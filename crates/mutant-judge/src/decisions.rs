//! The issue codes whose names speak of code without an effect, and what each one says about a mutant.

/// What an issue with a code says about the mutant that causes it.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum Decision {
    /// The code that the mutator writes has no effect, or another notation is better. This does not kill.
    Notation,
    /// The condition that the mutator writes, or an operand of it, always has the same result. This does not kill.
    ConstantCondition,
    /// The mutated condition checks an element of an array that never exists, or that always exists. This does not kill, but
    /// an issue at the index of the element does: the mutant selects another element.
    ConstantEntry,
    /// The branches of the mutated condition or jump include one that never runs. This does not kill.
    DeadBranch,
    /// A statement never runs because of the mutated condition or jump. This does not kill.
    DeadStatement,
    /// The issue is a fault of the mutant, for this reason. This kills.
    Kills(&'static str),
}

const CHANGED_TYPE: &str = "it reports the effect of a changed type";
const LOST_VALUE: &str = "the mutant discards a value that the original code uses";
const NOT_WRITTEN: &str = "no mutator writes the code that it reports";
const OTHER_CONSTANT: &str = "the mutant uses or declares a constant in another way than the original code";
const OTHER_DECLARATION: &str = "it reports a declaration at another place that the mutant no longer uses";
const REFUSED: &str = "PHP refuses the code, or the code fails when it runs";

/// The decision for each code, in the order of the codes.
const DECISIONS: &[(&str, Decision)] = &[
    ("always-matching-switch-case", Decision::DeadBranch),
    ("ambiguous-class-like-constant-access", Decision::Kills(OTHER_CONSTANT)),
    ("ambiguous-constant-inheritance", Decision::Kills(OTHER_CONSTANT)),
    ("assignment-to-constant", Decision::Kills(REFUSED)),
    ("dead-catch", Decision::Kills("the mutant no longer throws an exception that the original code catches")),
    ("deprecated-class-constant", Decision::Kills(OTHER_CONSTANT)),
    ("deprecated-constant", Decision::Kills(OTHER_CONSTANT)),
    ("direct-trait-constant-access", Decision::Kills(REFUSED)),
    ("docblock-type-contradiction", Decision::ConstantCondition),
    ("duplicate-array-key", Decision::Kills("an element of the array takes the place of another one")),
    ("duplicate-caught-type", Decision::Kills(NOT_WRITTEN)),
    ("duplicate-closure-use-variable", Decision::Kills(REFUSED)),
    ("duplicate-definition", Decision::Kills(REFUSED)),
    ("duplicate-enum-case-value", Decision::Kills(REFUSED)),
    ("duplicate-named-argument", Decision::Kills(REFUSED)),
    ("duplicate-switch-case", Decision::DeadBranch),
    ("empty-match-expression", Decision::Kills(REFUSED)),
    ("impossible-array-access", Decision::Kills(CHANGED_TYPE)),
    ("impossible-array-assignment", Decision::Kills(CHANGED_TYPE)),
    ("impossible-assignment", Decision::Kills(CHANGED_TYPE)),
    ("impossible-condition", Decision::ConstantCondition),
    ("impossible-key-check", Decision::ConstantCondition),
    ("impossible-nonnull-entry-check", Decision::ConstantEntry),
    ("impossible-null-type-comparison", Decision::ConstantCondition),
    ("impossible-type-comparison", Decision::ConstantCondition),
    ("incompatible-constant-access", Decision::Kills(OTHER_CONSTANT)),
    ("incompatible-constant-override", Decision::Kills(OTHER_CONSTANT)),
    ("incompatible-constant-type", Decision::Kills(OTHER_CONSTANT)),
    ("incompatible-constant-visibility", Decision::Kills(OTHER_CONSTANT)),
    ("invalid-class-constant-on-string", Decision::Kills(REFUSED)),
    ("invalid-constant-access", Decision::Kills(OTHER_CONSTANT)),
    ("invalid-constant-selector", Decision::Kills(OTHER_CONSTANT)),
    ("invalid-constant-value", Decision::Kills(OTHER_CONSTANT)),
    ("match-arm-always-true", Decision::DeadBranch),
    ("match-default-arm-always-executed", Decision::DeadBranch),
    ("match-expression-only-default-arm", Decision::Notation),
    ("match-subject-type-is-never", Decision::Kills(CHANGED_TYPE)),
    ("missing-constant-type", Decision::Kills(NOT_WRITTEN)),
    ("never-matching-switch-case", Decision::DeadBranch),
    ("never-return", Decision::Kills(CHANGED_TYPE)),
    ("non-documented-constant", Decision::Kills(OTHER_CONSTANT)),
    ("non-existent-class-constant", Decision::Kills(REFUSED)),
    ("non-existent-constant", Decision::Kills(REFUSED)),
    ("override-final-constant", Decision::Kills(REFUSED)),
    ("paradoxical-condition", Decision::ConstantCondition),
    ("redundant-cast", Decision::Kills(CHANGED_TYPE)),
    ("redundant-comparison", Decision::ConstantCondition),
    ("redundant-condition", Decision::ConstantCondition),
    ("redundant-condition-given-docblock-type", Decision::ConstantCondition),
    ("redundant-docblock-type", Decision::Kills(CHANGED_TYPE)),
    ("redundant-isset-check", Decision::ConstantCondition),
    ("redundant-key-check", Decision::ConstantCondition),
    ("redundant-logical-operation", Decision::ConstantCondition),
    ("redundant-nonnull-entry-check", Decision::ConstantEntry),
    ("redundant-nonnull-type-comparison", Decision::ConstantCondition),
    ("redundant-null-coalesce", Decision::ConstantCondition),
    ("redundant-nullsafe-operator", Decision::Kills(CHANGED_TYPE)),
    ("redundant-type-comparison", Decision::ConstantCondition),
    ("self-referencing-constant", Decision::Kills(REFUSED)),
    ("string-constant-selector", Decision::Kills(OTHER_CONSTANT)),
    ("trait-constant-override", Decision::Kills(OTHER_CONSTANT)),
    ("unavailable-class-constant", Decision::Kills(OTHER_CONSTANT)),
    ("unavailable-constant", Decision::Kills(OTHER_CONSTANT)),
    ("unevaluated-code", Decision::DeadStatement),
    ("unknown-constant-selector-type", Decision::Kills(OTHER_CONSTANT)),
    ("unreachable-else-clause", Decision::DeadBranch),
    ("unreachable-match-arm", Decision::DeadBranch),
    ("unreachable-match-default-arm", Decision::DeadBranch),
    ("unreachable-switch-case", Decision::DeadBranch),
    ("unreachable-switch-default", Decision::DeadBranch),
    ("unresolvable-class-constant", Decision::Kills(OTHER_CONSTANT)),
    ("unused-function-call", Decision::Kills(LOST_VALUE)),
    ("unused-method", Decision::Kills(OTHER_DECLARATION)),
    ("unused-method-call", Decision::Kills(LOST_VALUE)),
    ("unused-parameter", Decision::Kills(OTHER_DECLARATION)),
    ("unused-property", Decision::Kills(OTHER_DECLARATION)),
    ("unused-statement", Decision::Kills(LOST_VALUE)),
    ("unused-template-parameter", Decision::Kills(OTHER_DECLARATION)),
    ("useless-control-flow", Decision::DeadStatement),
];

/// Returns the decision for a code. A code without one kills.
pub(crate) fn get_decision(code: &str) -> Option<Decision> {
    DECISIONS.binary_search_by_key(&code, |(code, _)| *code).ok().map(|index| DECISIONS[index].1)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use pretty_assertions::assert_eq;

    use mago_analyzer::code::IssueCode;

    use super::*;

    /// The words in a code that can report the code of a mutator, and not a fault.
    const WORDS: [&str; 11] = [
        "always",
        "constant",
        "dead",
        "duplicate",
        "empty",
        "impossible",
        "never",
        "redundant",
        "unreachable",
        "unused",
        "useless",
    ];

    fn get_codes() -> BTreeSet<&'static str> {
        IssueCode::all().iter().map(IssueCode::as_str).collect()
    }

    #[test]
    fn each_code_without_an_effect_has_a_decision() {
        let has_word = |code: &&str| code.split('-').any(|part| WORDS.contains(&part));
        let undecided: Vec<_> =
            get_codes().into_iter().filter(has_word).filter(|code| get_decision(code).is_none()).collect();

        assert_eq!(undecided, Vec::<&str>::new(), "add a decision for these codes to `DECISIONS`");
    }

    #[test]
    fn the_decisions_are_sorted_and_name_real_codes() {
        let codes = get_codes();

        assert!(DECISIONS.is_sorted_by(|(first, _), (second, _)| first < second));
        assert_eq!(
            DECISIONS.iter().map(|(code, _)| *code).filter(|code| !codes.contains(code)).collect::<Vec<_>>(),
            [""; 0]
        );
    }
}
