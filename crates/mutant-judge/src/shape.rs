//! Reports of the analyzer that only name the code that a mutator writes.
//!
//! A mutant such as `if (true)` or `'a' . 'b'` looks strange, but this does not show that it has a fault. A report of the
//! strange code would hide that no test notices the mutant.

use mago_allocator::LocalArena;
use mago_database::file::File;
use mago_mutator::mutator::AnyMutator;
use mago_mutator::mutator::MutatorCategory;
use mago_reporting::Issue;
use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::cst::Conditional;
use mago_syntax::cst::Expression;
use mago_syntax::cst::IfBody;
use mago_syntax::cst::Literal;
use mago_syntax::cst::Node;
use mago_syntax::cst::Program;
use mago_syntax::cst::UnaryPrefixOperator;
use mago_syntax::parser::parse_file_with_settings;
use mago_syntax::settings::ParserSettings;

use crate::decisions::Decision;
use crate::decisions::get_decision;
use crate::issues::MutatedRange;

/// The mutators outside the categories of [`writes_condition`] that change an operator, a condition, or a literal.
const CONDITION_MUTATORS: [&str; 3] = ["negate-condition", SKIP_LOOP, "swap-coalesce-operands"];

/// The mutator that writes the condition `false`, or an empty array in a `foreach` loop.
const SKIP_LOOP: &str = "skip-loop";

/// The mutator that changes where a loop ends.
const SWAP_LOOP_JUMP: &str = "swap-loop-jump";

/// The code that a mutator writes, and the code that depends on it.
#[derive(Debug)]
struct Shape {
    mutator: &'static str,
    /// The text that the mutator writes.
    range: (u32, u32),
    /// The largest chain of operators around the range.
    operation: Option<(u32, u32)>,
    /// The operands at every level of that chain, and the chain, if the mutator writes a condition.
    operands: Vec<(u32, u32)>,
    /// The chain, if it is the index of an element of an array.
    index: Option<(u32, u32)>,
    /// The statement or the expression that selects a branch with that chain, or the loops that a jump leaves.
    controlled: Option<(u32, u32)>,
    /// The branch that never runs, if the chain is `true` or `false`.
    dead: Option<(u32, u32)>,
    /// The end of the function around the range.
    scope_end: u32,
}

/// Removes the issues that only report the code that the mutator writes, or the code that never runs because of it.
///
/// An issue at any other place stays, and so does an issue with the same code that comes from a changed type.
pub(crate) fn remove_shape_reports(
    new_issues: &mut Vec<Issue>,
    range: &MutatedRange,
    mutated_file: &File,
    parser_settings: ParserSettings,
) {
    if new_issues.is_empty() || !(writes_condition(range.mutator) || new_issues.iter().any(is_candidate)) {
        return;
    }

    let arena = LocalArena::new();
    let program = parse_file_with_settings(&arena, mutated_file, parser_settings);
    let shape = Shape::find(program, range);

    new_issues.retain(|issue| !shape.is_reported_by(issue));
}

fn is_candidate(issue: &Issue) -> bool {
    let decision = issue.code.as_deref().and_then(get_decision);

    decision.is_some_and(|decision| !matches!(decision, Decision::Kills(_)))
}

/// Whether the mutator changes an operator, a condition, or a literal, and not the type of an operand.
fn writes_condition(mutator: &str) -> bool {
    let has_category = || {
        AnyMutator::ALL.iter().map(AnyMutator::meta).any(|meta| {
            meta.code == mutator
                && matches!(
                    meta.category,
                    MutatorCategory::Comparison | MutatorCategory::Logic | MutatorCategory::Number
                )
        })
    };

    CONDITION_MUTATORS.contains(&mutator) || has_category()
}

impl Shape {
    fn find(program: &Program<'_>, range: &MutatedRange) -> Self {
        let path = find_path(Node::Program(program), range);
        let scope = path.iter().rposition(is_function_like).unwrap_or_default();
        let path = &path[scope..];

        let mut shape = Self {
            mutator: range.mutator,
            range: (range.start, range.mutated_end),
            operation: None,
            operands: Vec::new(),
            index: None,
            controlled: None,
            dead: None,
            scope_end: path[0].span().end.offset,
        };

        let operation = find_operation(path, range);
        shape.operation = operation.map(|(_, expression)| get_place(expression.span()));

        if range.mutator == SWAP_LOOP_JUMP {
            shape.controlled = path.iter().find(|node| is_loop(node)).map(|node| get_place(node.span()));
        } else if let Some((position, expression)) = operation
            && writes_condition(range.mutator)
            && (range.mutator != SKIP_LOOP || !matches!(path[..position].last(), Some(Node::Foreach(_))))
        {
            collect_operands(expression, &mut shape.operands);
            shape.index = is_index(&path[..position], expression).then(|| get_place(expression.span()));

            shape.controlled = find_controlled(&path[..position], expression.span());
            shape.dead = find_dead_branch(&path[..position], expression);
        }

        shape
    }

    fn is_reported_by(&self, issue: &Issue) -> bool {
        let (Some(code), Some(span)) = (issue.code.as_deref(), issue.primary_span()) else {
            return false;
        };

        let place = get_place(span);
        let is_in = |outer: Option<(u32, u32)>| outer.is_some_and(|outer| contains(outer, place));

        if is_in(self.dead) {
            return true;
        }

        match get_decision(code) {
            Some(Decision::Notation) => (place.0 <= self.range.1 && self.range.0 <= place.1) || is_in(self.operation),
            Some(Decision::ConstantCondition) => self.operands.contains(&place),
            Some(Decision::ConstantEntry) => self.operands.contains(&place) && self.index != Some(place),
            Some(Decision::DeadBranch) => is_in(self.controlled),
            Some(Decision::DeadStatement) => is_in(self.controlled.map(|(start, _)| (start, self.scope_end))),
            Some(Decision::Kills(reason)) => {
                tracing::trace!("`{code}` kills a mutant of `{}`: {reason}.", self.mutator);

                false
            }
            None => false,
        }
    }
}

/// Returns the nodes that contain the mutated range, from the outermost to the innermost.
fn find_path<'ast, 'arena>(root: Node<'ast, 'arena>, range: &MutatedRange) -> Vec<Node<'ast, 'arena>> {
    let mut path = vec![root];
    let mut next = Some(root);
    while let Some(node) = next.take() {
        node.visit_children(|child| {
            if next.is_none() && contains(get_place(child.span()), (range.start, range.mutated_end)) {
                next = Some(child);
            }
        });
        path.extend(next);
    }

    path
}

/// Returns the largest chain of operators around the mutated range, and its position in the path.
///
/// A mutant that removes an operand leaves an empty range at the edge of the other one, which can be any expression.
fn find_operation<'ast, 'arena>(
    path: &[Node<'ast, 'arena>],
    range: &MutatedRange,
) -> Option<(usize, &'ast Expression<'arena>)> {
    let mut expressions = path.iter().enumerate().rev().filter_map(|(position, node)| match node {
        Node::Expression(expression) => Some((position, *expression)),
        _ => None,
    });

    let mut operation = expressions.next()?;
    for (position, expression) in expressions {
        let (start, end) = get_place(expression.span());
        let is_edge = range.start == range.mutated_end && (start == range.start || end == range.start);
        if !is_edge && get_operands(expression).is_empty() {
            break;
        }

        operation = (position, expression);
    }

    Some(operation)
}

fn get_operands<'ast, 'arena>(expression: &'ast Expression<'arena>) -> Vec<&'ast Expression<'arena>> {
    match expression {
        Expression::Parenthesized(parenthesized) => vec![parenthesized.expression],
        Expression::Binary(binary) => vec![binary.lhs, binary.rhs],
        Expression::UnaryPrefix(unary)
            if matches!(unary.operator, UnaryPrefixOperator::Not(_) | UnaryPrefixOperator::Negation(_)) =>
        {
            vec![unary.operand]
        }
        _ => Vec::new(),
    }
}

fn collect_operands(expression: &Expression<'_>, places: &mut Vec<(u32, u32)>) {
    places.push(get_place(expression.span()));
    for operand in get_operands(expression) {
        collect_operands(operand, places);
    }
}

/// Returns the place of the code that a condition selects a branch of. `path` ends above the condition.
fn find_controlled(path: &[Node<'_, '_>], condition: Span) -> Option<(u32, u32)> {
    let parent = path.last()?;
    let is_condition = |expression: &Expression<'_>| expression.span() == condition;
    let get_enclosing = |is_match: fn(&Node<'_, '_>) -> bool| path.iter().rev().find(|node| is_match(node)).copied();

    let controlled = match parent {
        Node::If(_) | Node::While(_) | Node::DoWhile(_) | Node::For(_) => Some(*parent),
        Node::IfStatementBodyElseIfClause(_) | Node::IfColonDelimitedBodyElseIfClause(_) => {
            get_enclosing(|node| matches!(node, Node::If(_)))
        }
        Node::Conditional(Conditional { condition, .. }) if is_condition(condition) => Some(*parent),
        Node::MatchExpressionArm(arm) if arm.conditions.iter().any(|condition| is_condition(condition)) => {
            get_enclosing(|node| matches!(node, Node::Match(_)))
        }
        Node::SwitchExpressionCase(case) if is_condition(case.expression) => {
            get_enclosing(|node| matches!(node, Node::Switch(_)))
        }
        _ => None,
    };

    controlled.map(|node| get_place(node.span()))
}

/// Returns the place of the branch that never runs, if the condition is `true` or `false`. `path` ends above the condition.
fn find_dead_branch(path: &[Node<'_, '_>], condition: &Expression<'_>) -> Option<(u32, u32)> {
    let value = match condition {
        Expression::Literal(Literal::True(_)) => true,
        Expression::Literal(Literal::False(_)) => false,
        _ => return None,
    };
    let if_end = path.iter().rev().find(|node| matches!(node, Node::If(_))).map(|node| node.span().end.offset);
    let split = |start: u32, end: u32| if value { if_end.map(|if_end| (end, if_end)) } else { Some((start, end)) };

    match path.last()? {
        Node::If(r#if) => {
            let (start, end) = match &r#if.body {
                IfBody::Statement(body) => get_place(body.statement.span()),
                IfBody::ColonDelimited(body) => {
                    let clauses = body.else_if_clauses.iter().map(HasSpan::span);
                    let next = clauses.chain(body.else_clause.iter().map(HasSpan::span)).next();

                    (body.colon.end.offset, next.unwrap_or(body.endif.span).start.offset)
                }
            };

            split(start, end)
        }
        Node::IfStatementBodyElseIfClause(clause) => {
            let (start, end) = get_place(clause.statement.span());

            split(start, end)
        }
        Node::IfColonDelimitedBodyElseIfClause(clause) => split(clause.colon.end.offset, clause.span().end.offset),
        Node::Conditional(conditional) if conditional.condition.span() == condition.span() => {
            if value {
                Some(get_place(conditional.r#else.span()))
            } else {
                conditional.then.map(|then| get_place(then.span()))
            }
        }
        Node::While(r#loop) if !value => Some(get_place(r#loop.body.span())),
        Node::For(r#loop) if !value => Some(get_place(r#loop.body.span())),
        _ => None,
    }
}

/// Determines whether an expression selects an element of an array. `path` ends above the expression.
fn is_index(path: &[Node<'_, '_>], expression: &Expression<'_>) -> bool {
    let parent = path.iter().rev().find(|node| !matches!(node, Node::Expression(_)));

    matches!(parent, Some(Node::ArrayAccess(access)) if access.index.span() == expression.span())
}

fn is_function_like(node: &Node<'_, '_>) -> bool {
    matches!(
        node,
        Node::Function(_) | Node::Method(_) | Node::PropertyHook(_) | Node::Closure(_) | Node::ArrowFunction(_)
    )
}

fn is_loop(node: &Node<'_, '_>) -> bool {
    matches!(node, Node::DoWhile(_) | Node::For(_) | Node::Foreach(_) | Node::While(_))
}

fn get_place(span: Span) -> (u32, u32) {
    (span.start.offset, span.end.offset)
}

fn contains(outer: (u32, u32), inner: (u32, u32)) -> bool {
    outer.0 <= inner.0 && inner.1 <= outer.1
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::borrow::Cow;

    use pretty_assertions::assert_eq;

    use mago_database::file::FileType;
    use mago_reporting::Annotation;
    use mago_span::Position;

    use super::*;

    /// Determines whether an issue at the text `place` of the mutated statements kills the mutant.
    ///
    /// The marks `«` and `»` are around the text that the mutator writes, and they are not in the code.
    fn kills(mutator: &'static str, code: &str, statements: &str, place: &str) -> bool {
        let contents = format!("<?php function f($a, $b) {{ {statements} }} g();");
        let start = contents.find('«').unwrap();
        let contents = contents.replacen('«', "", 1);
        let end = contents.find('»').unwrap();
        let contents = contents.replacen('»', "", 1);

        let file = File::new(Cow::Borrowed(b"a.php"), FileType::Host, None, Cow::Owned(contents.clone().into_bytes()));
        let range = MutatedRange {
            file_id: file.id,
            start: start as u32,
            original_end: start as u32,
            mutated_end: end as u32,
            mutator,
        };

        let offset = contents.rfind(place).unwrap() as u32;
        let span = Span::new(file.id, Position::new(offset), Position::new(offset + place.len() as u32));
        let mut issues = vec![Issue::error("Message.").with_code(code).with_annotation(Annotation::primary(span))];
        remove_shape_reports(&mut issues, &range, &file, ParserSettings::default());

        !issues.is_empty()
    }

    #[test]
    fn notation_of_the_mutant_does_not_kill() {
        let arm = "match ($a) { default => 1 }";
        for (mutator, code, statements, place) in [
            ("remove-match-arm", "match-expression-only-default-arm", "return match ($a) { «»default => 1 };", arm),
            (
                "swap-concat-operands",
                "match-expression-only-default-arm",
                "$x = «$a . 'b'» . match ($a) { default => 1 };",
                arm,
            ),
        ] {
            assert!(!kills(mutator, code, statements, place), "{mutator} {code}");
        }

        let two = "f(match ($b) { «»default => 2 }); return match ($a) { default => 1 };";
        assert!(kills("remove-match-arm", "match-expression-only-default-arm", two, arm));
        assert!(kills("increment-number", "duplicate-array-key", "return [«1» => $a, 1 => $b];", "1"));
    }

    #[test]
    fn a_constant_condition_kills_only_at_another_place() {
        let condition = "if ($a >= 0 «||» !($a > 9)) { return $a > 9; }";
        for place in ["$a >= 0 || !($a > 9)", "$a >= 0", "!($a > 9)"] {
            assert!(!kills("swap-logical-operator", "redundant-condition", condition, place), "{place}");
        }

        for code in ["impossible-key-check", "redundant-key-check", "redundant-nonnull-entry-check"] {
            let condition = "if ($b «||» isset($a[0])) { return isset($a[1]); }";
            assert!(!kills("swap-logical-operator", code, condition, "isset($a[0])"), "{code}");
            assert!(kills("swap-logical-operator", code, condition, "isset($a[1])"), "{code}");
        }

        assert!(kills("swap-logical-operator", "redundant-condition", condition, "$a > 9"));
        assert!(kills("swap-logical-operator", "invalid-operand", condition, "$a >= 0"));
        assert!(kills("flip-boolean", "redundant-condition", "if («true») { a(); } if ($b) { a(); }", "$b"));
        assert!(kills("swap-logical-operator", "docblock-type-contradiction", "return $a «&&» h($b);", "$b"));
    }

    #[test]
    fn a_constant_condition_of_a_changed_type_kills() {
        let compare = "if («$a» === 4) { a(); }";
        assert!(kills("unwrap-call", "impossible-condition", compare, "$a === 4"));
        assert!(!kills("decrement-number", "impossible-condition", "if ($a === «-1») { a(); }", "$a === -1"));

        let index = "return $a[«1»] === 'b';";
        assert!(kills("increment-number", "redundant-comparison", index, "$a[1]"));
        assert!(kills("increment-number", "redundant-null-coalesce", "return $a[«1»] ?? null;", "$a[1]"));
        for index in ["return isset($a[«1»]);", "return isset($a[$b - «1»]);"] {
            let place = if index.contains('-') { "$b - 1" } else { "1" };
            assert!(kills("increment-number", "impossible-nonnull-entry-check", index, place), "{index}");
        }
        assert!(!kills("increment-number", "redundant-comparison", "return $a[$b > «1»];", "$b > 1"));
        assert!(!kills("swap-coalesce-operands", "redundant-null-coalesce", "return «$b ?? $a»;", "$b"));
        assert!(!kills("negate-comparison", "redundant-comparison", "return $a «!==» $b;", "$a !== $b"));
        assert!(kills("increment-number", "redundant-comparison", "h(«2»); return $a === $b;", "$a === $b"));
        assert!(kills("skip-loop", "redundant-condition", "foreach («[]» as $b) { a($b); }", "[]"));
        assert!(!kills("skip-loop", "redundant-condition", "while («false») { a(); }", "false"));
        assert!(!kills("swap-logical-operator", "redundant-logical-operation", "return $a «or» $b;", "$a"));
    }

    #[test]
    fn code_that_never_runs_does_not_kill() {
        for (mutator, statements, place) in [
            ("flip-boolean", "if («false») { a($b); } else { b(); }", "$b"),
            ("flip-boolean", "if («true») { a(); } elseif ($a) { b($b); }", "$b"),
            ("flip-boolean", "if ($a) { a(); } elseif («true») { a(); } else { b($b); }", "$b"),
            ("flip-boolean", "if ($a): a(); elseif («false»): b($b); endif;", "$b"),
            ("flip-boolean", "if («true»): a(); else: b($b); endif;", "$b"),
            ("flip-boolean", "return «true» ? $a : $b;", "$b"),
            ("flip-boolean", "return «false» ? $b : $a;", "$b"),
            ("skip-loop", "while («false») { b($b); }", "$b"),
            ("skip-loop", "for (; «false»;) { b($b); }", "$b"),
        ] {
            assert!(!kills(mutator, "invalid-argument", statements, place), "{statements}");
        }

        for (mutator, statements, place) in [
            ("flip-boolean", "if («true») { a($b); } else { b(); }", "$b"),
            ("flip-boolean", "if («false») { a(); } else { b($b); }", "$b"),
            ("flip-boolean", "return «true» ? $b : $a;", "$b"),
            ("skip-loop", "do { b($b); } while («false»);", "$b"),
            ("flip-boolean", "if («false») { a(); } b($b);", "$b"),
            ("flip-boolean", "if (!«true») { b($b); }", "$b"),
        ] {
            assert!(kills(mutator, "invalid-argument", statements, place), "{statements}");
        }
    }

    #[test]
    fn unreachable_code_kills_only_apart_from_the_condition() {
        for (mutator, code, statements, place) in [
            ("flip-boolean", "unevaluated-code", "while («true») { a(); } return $b;", "return $b;"),
            ("swap-loop-jump", "unevaluated-code", "while (true) { if ($a) { «continue»; } } return $b;", "return $b;"),
            (
                "swap-logical-operator",
                "unreachable-else-clause",
                "if ($a «||» $b) { a(); } elseif ($a) {} else { b(); }",
                "{ b(); }",
            ),
            ("increment-number", "unreachable-match-arm", "return match ($a) { «2» => 1, 3 => 2 };", "3 => 2"),
            ("negate-comparison", "unreachable-else-clause", "if ($a «!==» $b) { a(); } else { b(); }", "{ b(); }"),
            ("increment-number", "duplicate-switch-case", "switch ($a) { case «2»: a(); break; case 2: b(); }", "2"),
            ("increment-number", "never-matching-switch-case", "switch ($a) { case «2»: a(); }", "2"),
            (
                "increment-number",
                "match-default-arm-always-executed",
                "return match ($a) { «2» => 1, default => 2 };",
                "default => 2",
            ),
        ] {
            assert!(!kills(mutator, code, statements, place), "{statements}");
        }

        let two = "$x = match ($a) { «2» => 1 }; return match ($a) { 3 => 2 };";
        assert!(kills("increment-number", "unreachable-match-arm", two, "3 => 2"));
        assert!(kills("unwrap-call", "unevaluated-code", "h(«$a»); return $b;", "return $b;"));
        assert!(kills("flip-boolean", "unevaluated-code", "if («true») { return; }", "g();"));
        assert!(kills("increment-number", "never-matching-switch-case", "$x = «2»; switch ($a) { case 1: a(); }", "1"));
    }

    #[test]
    fn the_names_of_the_mutators_exist() {
        let is_known = |name: &&str| AnyMutator::ALL.iter().any(|mutator| mutator.meta().code == *name);

        assert!(CONDITION_MUTATORS.iter().chain(&[SWAP_LOOP_JUMP]).all(is_known));
        for (mutator, expected) in [
            ("skip-loop", true),
            ("negate-comparison", true),
            ("swap-logical-operator", true),
            ("replace-double-arrow", false),
            ("swap-arithmetic-operator", false),
        ] {
            assert_eq!(writes_condition(mutator), expected, "{mutator}");
        }
    }
}
