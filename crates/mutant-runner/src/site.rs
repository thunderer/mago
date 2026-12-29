use std::collections::BTreeMap;
use std::collections::BTreeSet;

use mago_mutator::mutant::Mutant;
use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::cst::Access;
use mago_syntax::cst::ArrowFunction;
use mago_syntax::cst::AssignmentOperator;
use mago_syntax::cst::BinaryOperator;
use mago_syntax::cst::Call;
use mago_syntax::cst::ClassLikeConstantSelector;
use mago_syntax::cst::DeclareBody;
use mago_syntax::cst::Expression;
use mago_syntax::cst::ForBody;
use mago_syntax::cst::ForeachBody;
use mago_syntax::cst::Match;
use mago_syntax::cst::MatchArm;
use mago_syntax::cst::Node;
use mago_syntax::cst::Statement;
use mago_syntax::cst::Try;
use mago_syntax::cst::UnaryPrefixOperator;
use mago_syntax::cst::Variable;
use mago_syntax::cst::WhileBody;

use crate::instrumentation::get_target;

const SUPERGLOBALS: [&[u8]; 10] = [
    b"$this",
    b"$GLOBALS",
    b"$_SERVER",
    b"$_GET",
    b"$_POST",
    b"$_FILES",
    b"$_COOKIE",
    b"$_SESSION",
    b"$_REQUEST",
    b"$_ENV",
];

/// A part of a function body that PHP executes only after it executes a probe in front of it.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) struct Site {
    pub(crate) span: Span,
    pub(crate) kind: SiteKind,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum SiteKind {
    /// A statement in a list, so another statement can stand in front of it.
    Statement,
    /// The only statement of a branch or a loop without braces.
    SingleStatement,
    /// An expression that PHP does not always evaluate, such as an arm of `match` or the right side of `&&`.
    Expression,
}

/// A part that a mutant can remove as a whole, although PHP does not always execute it. The mutant has an effect only
/// if PHP executes the first code in the part, so its place is the one of this code.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
struct Clause {
    /// The code that every removal of the part covers.
    span: Span,
    /// The largest range of a removal that changes nothing else, such as the commas around an arm of `match` or the space before a `catch`.
    outer: Span,
    first: Span,
}

/// The places for probes in the function bodies of a file, by the start of the body.
#[derive(Debug, Default)]
pub(crate) struct Sites {
    bodies: BTreeMap<u32, BodySites>,
}

/// The places for probes in one function body, without the ones in the function bodies inside it.
#[derive(Debug, Default)]
pub(crate) struct BodySites {
    sites: Vec<Site>,
    clauses: Vec<Clause>,
    /// Whether a call of the function can change what a later call does, or whether PHP can jump over a probe.
    is_indivisible: bool,
}

/// What decides whether the evaluation of an expression can have an effect.
#[derive(Debug, Default)]
struct ExpressionTraits {
    has_variables: bool,
    /// Whether there is an operator that can run code of an object, such as `__toString()`.
    can_call_objects: bool,
}

#[derive(Debug, Clone, Copy)]
struct Scope {
    body: Option<u32>,
    /// Whether the code is a constant expression, or a parameter.
    is_declaration: bool,
    /// Whether the code is in a string, or in an assertion, whose text PHP can show.
    is_text: bool,
}

impl Sites {
    pub(crate) fn collect(root: Node<'_, '_>) -> Self {
        let mut sites = Self::default();
        let mut single_statements = BTreeSet::new();
        let mut stack = vec![(root, Scope { body: None, is_declaration: false, is_text: false })];

        while let Some((node, mut scope)) = stack.pop() {
            if let Some((_, body)) = get_target(node) {
                scope = Scope { body: Some(body.content().start), is_declaration: false, ..scope };
            }

            if is_declaration(node) {
                scope.is_declaration = true;
            }

            if is_text(node) {
                scope.is_text = true;
            }

            if let Some(statement) = get_single_statement(node) {
                single_statements.insert(statement.span().start.offset);
            }

            if let Some(start) = scope.body {
                let body = sites.bodies.entry(start).or_default();
                body.is_indivisible |= keeps_state(node);

                if !scope.is_declaration && !scope.is_text {
                    body.sites.extend(get_sites(node, &single_statements));
                    body.clauses.extend(get_clauses(node));
                }
            }

            let first_child = stack.len();
            node.visit_children(|child| stack.push((child, scope)));
            stack[first_child..].reverse();
        }

        sites
    }

    /// Returns the places in the body with the given start, if the tests that execute one of them are the only ones that can
    /// detect a change of it.
    pub(crate) fn get(&self, body: u32) -> Option<&BodySites> {
        self.bodies.get(&body).filter(|sites| !sites.is_indivisible)
    }
}

impl BodySites {
    /// Returns the smallest place that contains the change of `mutant`. If the mutant removes a whole clause, this is the place
    /// of the first code in the clause, and not the one of the statement around it.
    pub(crate) fn find_site(&self, mutant: &Mutant) -> Option<Site> {
        let span =
            self.clauses.iter().find(|clause| clause.is_changed_by(mutant)).map_or(mutant.span, |clause| clause.first);

        self.sites.iter().copied().filter(|site| contains(site.span, span)).min_by_key(|site| site.span.length())
    }
}

impl Clause {
    /// Checks if `mutant` removes the clause and nothing else.
    fn is_changed_by(&self, mutant: &Mutant) -> bool {
        let Self { span, outer, .. } = *self;
        let is_in_range = outer.start <= mutant.span.start
            && mutant.span.start <= span.start
            && span.end <= mutant.span.end
            && mutant.span.end <= outer.end;

        is_in_range && mutant.replacement.trim_ascii().is_empty()
    }
}

impl ExpressionTraits {
    /// Adds the parts of `expression`, and checks if all of them are free of side effects.
    fn add(&mut self, expression: &Expression<'_>) -> bool {
        match expression {
            Expression::Parenthesized(parenthesized) => self.add(parenthesized.expression),
            Expression::Literal(_) | Expression::ConstantAccess(_) => true,
            Expression::Variable(Variable::Direct(variable)) => {
                self.has_variables = true;

                !SUPERGLOBALS.contains(&variable.name)
            }
            Expression::Access(Access::ClassConstant(access)) => {
                matches!(access.constant, ClassLikeConstantSelector::Identifier(_))
                    && matches!(access.class, Expression::Self_(_) | Expression::Static(_) | Expression::Parent(_))
            }
            Expression::UnaryPrefix(unary) => self.add_unary_operator(&unary.operator) && self.add(unary.operand),
            Expression::Binary(binary) if binary.operator.is_instanceof() => {
                matches!(
                    binary.rhs,
                    Expression::Identifier(_) | Expression::Self_(_) | Expression::Static(_) | Expression::Parent(_)
                ) && self.add(binary.lhs)
            }
            Expression::Binary(binary) => {
                self.add_binary_operator(&binary.operator);

                self.add(binary.lhs) && self.add(binary.rhs)
            }
            Expression::Conditional(conditional) => {
                self.add(conditional.condition)
                    && conditional.then.is_none_or(|then| self.add(then))
                    && self.add(conditional.r#else)
            }
            _ => false,
        }
    }

    fn add_unary_operator(&mut self, operator: &UnaryPrefixOperator<'_>) -> bool {
        match operator {
            UnaryPrefixOperator::Not(_) | UnaryPrefixOperator::BoolCast(..) | UnaryPrefixOperator::BooleanCast(..) => {
                true
            }
            UnaryPrefixOperator::Plus(_)
            | UnaryPrefixOperator::Negation(_)
            | UnaryPrefixOperator::BitwiseNot(_)
            | UnaryPrefixOperator::IntCast(..)
            | UnaryPrefixOperator::IntegerCast(..)
            | UnaryPrefixOperator::FloatCast(..)
            | UnaryPrefixOperator::DoubleCast(..)
            | UnaryPrefixOperator::StringCast(..) => {
                self.can_call_objects = true;

                true
            }
            _ => false,
        }
    }

    fn add_binary_operator(&mut self, operator: &BinaryOperator<'_>) {
        self.can_call_objects |= !matches!(
            operator,
            BinaryOperator::And(_)
                | BinaryOperator::Or(_)
                | BinaryOperator::LowAnd(_)
                | BinaryOperator::LowOr(_)
                | BinaryOperator::LowXor(_)
                | BinaryOperator::NullCoalesce(_)
                | BinaryOperator::Identical(_)
                | BinaryOperator::NotIdentical(_)
        );
    }
}

/// Checks if a change at `inner` is a change of the code at `outer`. An insertion after the last byte is not.
fn contains(outer: Span, inner: Span) -> bool {
    (outer.start..outer.end).contains(&inner.start) && inner.end <= outer.end
}

fn get_sites(node: Node<'_, '_>, single_statements: &BTreeSet<u32>) -> Vec<Site> {
    let expression = |expression: &Expression<'_>| Site { span: expression.span(), kind: SiteKind::Expression };

    match node {
        Node::Statement(statement) => {
            let span = statement.span();
            let is_single = single_statements.contains(&span.start.offset);
            if !can_follow_probe(statement) || (is_single && statement.terminates_scripting()) {
                return Vec::new();
            }

            vec![Site { span, kind: if is_single { SiteKind::SingleStatement } else { SiteKind::Statement } }]
        }
        Node::IfStatementBodyElseIfClause(clause) => vec![expression(clause.condition)],
        Node::IfColonDelimitedBodyElseIfClause(clause) => vec![expression(clause.condition)],
        Node::Conditional(conditional) => {
            conditional.then.into_iter().chain(std::iter::once(conditional.r#else)).map(expression).collect()
        }
        Node::MatchArm(arm) => vec![expression(arm.expression())],
        Node::ArrowFunction(ArrowFunction { ampersand: None, expression: body, .. }) => vec![expression(body)],
        Node::Assignment(assignment) if matches!(assignment.operator, AssignmentOperator::Coalesce(_)) => {
            vec![expression(assignment.rhs)]
        }
        Node::Binary(binary)
            if matches!(
                binary.operator,
                BinaryOperator::And(_)
                    | BinaryOperator::Or(_)
                    | BinaryOperator::LowAnd(_)
                    | BinaryOperator::LowOr(_)
                    | BinaryOperator::NullCoalesce(_)
            ) =>
        {
            vec![expression(binary.rhs)]
        }
        _ => Vec::new(),
    }
}

fn get_clauses(node: Node<'_, '_>) -> Vec<Clause> {
    match node {
        Node::Match(r#match) => get_arms(r#match),
        Node::Try(r#try) => get_catches(r#try),
        _ => Vec::new(),
    }
}

/// Returns the arms whose conditions have no effect. PHP evaluates the other conditions also if it does not take their arm.
fn get_arms(r#match: &Match<'_>) -> Vec<Clause> {
    let arms = r#match.arms.as_slice();
    let mut clauses = Vec::with_capacity(arms.len());
    let mut start = r#match.left_brace.end;
    for (index, arm) in arms.iter().enumerate() {
        let span = arm.span();
        let end = arms.get(index + 1).map_or(r#match.right_brace.start, |next| next.span().start);
        let has_effect = match arm {
            MatchArm::Expression(arm) => !arm.conditions.iter().all(|condition| is_free_of_effects(condition)),
            MatchArm::Default(_) => false,
        };

        if !has_effect {
            clauses.push(Clause { span, outer: span.from_start(start).to_end(end), first: arm.expression().span() });
        }

        start = span.end;
    }

    clauses
}

/// Checks if PHP can leave out the evaluation of `expression`, because it only reads local variables, literals, and constants
/// that do not load a class.
fn is_free_of_effects(expression: &Expression<'_>) -> bool {
    let mut traits = ExpressionTraits::default();

    traits.add(expression) && !(traits.can_call_objects && traits.has_variables)
}

/// Returns the `catch` clauses of a `try` statement that have code.
fn get_catches(r#try: &Try<'_>) -> Vec<Clause> {
    let mut clauses = Vec::with_capacity(r#try.catch_clauses.len());
    let mut start = r#try.block.span().end;
    for clause in &r#try.catch_clauses {
        let span = clause.span();
        if let Some(first) = find_first_statement(clause.block.statements.as_slice()) {
            clauses.push(Clause { span, outer: span.from_start(start), first });
        }

        start = span.end;
    }

    clauses
}

/// Returns the first statement that does something, also if it is in a block.
fn find_first_statement(statements: &[Statement<'_>]) -> Option<Span> {
    statements.iter().find_map(|statement| match statement {
        Statement::Block(block) => find_first_statement(block.statements.as_slice()),
        Statement::Noop(_) | Statement::OpeningTag(_) | Statement::ClosingTag(_) => None,
        statement => Some(statement.span()),
    })
}

/// Checks if a statement can come after another one on the same line, and starts to run at its start.
fn can_follow_probe(statement: &Statement<'_>) -> bool {
    matches!(
        statement,
        Statement::Try(_)
            | Statement::Foreach(_)
            | Statement::For(_)
            | Statement::While(_)
            | Statement::DoWhile(_)
            | Statement::Continue(_)
            | Statement::Break(_)
            | Statement::Switch(_)
            | Statement::If(_)
            | Statement::Return(_)
            | Statement::Expression(_)
            | Statement::Echo(_)
            | Statement::Unset(_)
    )
}

/// Returns the statement that `node` runs without a list of statements around it.
fn get_single_statement<'ast, 'arena>(node: Node<'ast, 'arena>) -> Option<&'ast Statement<'arena>> {
    match node {
        Node::IfStatementBody(body) => Some(body.statement),
        Node::IfStatementBodyElseIfClause(clause) => Some(clause.statement),
        Node::IfStatementBodyElseClause(clause) => Some(clause.statement),
        Node::ForBody(ForBody::Statement(statement))
        | Node::ForeachBody(ForeachBody::Statement(statement))
        | Node::WhileBody(WhileBody::Statement(statement))
        | Node::DeclareBody(DeclareBody::Statement(statement)) => Some(statement),
        Node::DoWhile(r#loop) => Some(r#loop.statement),
        _ => None,
    }
}

fn is_declaration(node: Node<'_, '_>) -> bool {
    matches!(
        node,
        Node::FunctionLikeParameterList(_)
            | Node::AttributeList(_)
            | Node::ClassLikeConstant(_)
            | Node::Property(_)
            | Node::EnumCase(_)
            | Node::Constant(_)
            | Node::Static(_)
            | Node::DeclareItem(_)
    )
}

fn is_text(node: Node<'_, '_>) -> bool {
    match node {
        Node::CompositeString(_) => true,
        Node::Call(Call::Function(call)) => matches!(
            call.function,
            Expression::Identifier(identifier) if identifier.last_segment().eq_ignore_ascii_case(b"assert")
        ),
        _ => false,
    }
}

/// Checks if a function with `node` in its body can act in another way when it runs again, or can jump over code.
fn keeps_state(node: Node<'_, '_>) -> bool {
    match node {
        Node::Static(_) | Node::Global(_) | Node::Label(_) => true,
        Node::Access(Access::StaticProperty(_)) => true,
        Node::Variable(Variable::Direct(variable)) => variable.name == b"$GLOBALS",
        _ => false,
    }
}
