use mago_database::file::File;
use mago_names::ResolvedNames;
use mago_php_version::PHPVersion;
use mago_span::HasSpan;
use mago_span::Span;
use mago_syntax::cst::Access;
use mago_syntax::cst::Binary;
use mago_syntax::cst::BinaryOperator;
use mago_syntax::cst::CompositeString;
use mago_syntax::cst::Conditional;
use mago_syntax::cst::Construct;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Identifier;
use mago_syntax::cst::Literal;
use mago_syntax::cst::Node;
use mago_syntax::cst::Statement;
use mago_syntax::cst::UnaryPrefix;
use mago_syntax::token::GetPrecedence;
use mago_syntax::token::Precedence;
use mago_text_edit::TextEdit;

use crate::facts::Facts;
use crate::mutator::utils::unwrap_parenthesized;

/// The functions that write to their first argument.
pub(crate) const REFERENCE_FUNCTIONS: &[&str] = &[
    "array_multisort",
    "array_pop",
    "array_push",
    "array_shift",
    "array_splice",
    "array_unshift",
    "array_walk",
    "array_walk_recursive",
    "arsort",
    "asort",
    "end",
    "krsort",
    "ksort",
    "natcasesort",
    "natsort",
    "next",
    "prev",
    "reset",
    "rsort",
    "settype",
    "shuffle",
    "sort",
    "uasort",
    "uksort",
    "usort",
];

/// The edits of one mutant.
#[derive(Debug)]
pub(crate) struct ProposedEdits {
    pub(crate) edits: Vec<TextEdit>,
    /// Whether the mutant is valid only if no other class-like needs the original visibility of a method.
    pub(crate) needs_hierarchy: bool,
}

/// What a mutator sees of the program, and where it proposes its changes.
#[derive(Debug)]
#[allow(clippy::partial_pub_fields)]
pub struct MutationContext<'ctx, 'arena> {
    pub php_version: PHPVersion,
    pub source_file: &'ctx File,
    pub resolved_names: &'ctx ResolvedNames<'arena>,
    /// What is known about the project of the file.
    pub facts: &'ctx dyn Facts,
    ancestors: Vec<Node<'ctx, 'arena>>,
    proposals: Vec<ProposedEdits>,
}

impl<'ctx, 'arena> MutationContext<'ctx, 'arena> {
    #[must_use]
    pub fn new(
        php_version: PHPVersion,
        source_file: &'ctx File,
        resolved_names: &'ctx ResolvedNames<'arena>,
        facts: &'ctx dyn Facts,
    ) -> Self {
        Self {
            php_version,
            source_file,
            resolved_names,
            facts,
            ancestors: Vec::with_capacity(32),
            proposals: Vec::new(),
        }
    }

    /// Returns the nodes that enclose the current node, from the program down to its immediate parent.
    #[inline]
    #[must_use]
    pub fn ancestors(&self) -> &[Node<'ctx, 'arena>] {
        &self.ancestors
    }

    /// Returns the closest ancestor that is not a wrapper, such as an expression or a pair of parentheses.
    #[must_use]
    pub fn get_parent(&self) -> Option<Node<'ctx, 'arena>> {
        self.parents().next()
    }

    /// Returns the ancestors that are not wrappers, from the immediate parent up to the program.
    pub fn parents(&self) -> impl Iterator<Item = Node<'ctx, 'arena>> + '_ {
        self.ancestors.iter().rev().copied().filter(|node| !is_wrapper(node))
    }

    /// Determines whether the file declares `strict_types=1`.
    #[must_use]
    pub fn has_strict_types(&self) -> bool {
        let Some(Node::Program(program)) = self.ancestors.first() else {
            return false;
        };

        program.statements.iter().any(|statement| {
            matches!(statement, Statement::Declare(declare) if declare.items.iter().any(|item| {
                item.name.value.eq_ignore_ascii_case(b"strict_types")
                    && matches!(item.value, Expression::Literal(Literal::Integer(integer)) if integer.value == Some(1))
            }))
        })
    }

    /// Determines whether `function`, the callee of a call, names one of the given global functions.
    #[must_use]
    pub fn is_function_named(&self, function: &Expression<'arena>, names: &[&str]) -> bool {
        let Expression::Identifier(identifier) = unwrap_parenthesized(function) else {
            return false;
        };

        let name = self.get_global_name(identifier);

        names.iter().any(|candidate| name.eq_ignore_ascii_case(candidate.as_bytes()))
    }

    /// Returns the name of the global function or constant that `identifier` falls back to.
    #[must_use]
    pub fn get_global_name(&self, identifier: &Identifier<'arena>) -> &'arena [u8] {
        get_global_name(self.resolved_names, identifier)
    }

    /// Returns the source text at the given span.
    #[inline]
    #[must_use]
    pub fn get_text(&self, span: Span) -> &'ctx [u8] {
        &self.source_file.contents[span.to_range_usize()]
    }

    /// Proposes a mutant that replaces the text at `span`.
    pub fn propose(&mut self, span: Span, replacement: impl Into<Vec<u8>>) {
        self.propose_edits(vec![TextEdit::replace(span, replacement)]);
    }

    /// Proposes one mutant that consists of several edits.
    pub fn propose_edits(&mut self, edits: Vec<TextEdit>) {
        self.proposals.push(ProposedEdits { edits, needs_hierarchy: false });
    }

    /// Proposes a mutant that gives the current node, a method, a narrower visibility.
    ///
    /// If `needs_hierarchy` is true, the parents of the class-like can forbid the change, and the source file alone cannot
    /// show it.
    pub fn propose_visibility(&mut self, edit: TextEdit, needs_hierarchy: bool) {
        self.proposals.push(ProposedEdits { edits: vec![edit], needs_hierarchy });
    }

    /// Proposes a mutant that replaces the operator at `span`.
    pub fn propose_operator(&mut self, span: Span, replacement: &[u8]) {
        let edit = self.replace_token(span, replacement);

        self.propose_edits(vec![edit]);
    }

    /// Proposes a mutant that replaces the operator of `binary`, the current node.
    ///
    /// Parentheses keep the operands, and the place of the operation in its parent, as they are.
    pub fn propose_binary_operator(&mut self, binary: &Binary<'arena>, replacement: BinaryOperator<'arena>) {
        let precedence = replacement.precedence();
        let mut edits = vec![self.replace_token(binary.operator.span(), replacement.as_bytes())];

        if get_operator_precedence(binary.lhs).is_some_and(|operand| operand < precedence) {
            parenthesize(binary.lhs.span(), &mut edits);
        }

        if get_operator_precedence(binary.rhs).is_some_and(|operand| operand <= precedence) {
            parenthesize(binary.rhs.span(), &mut edits);
        }

        if self.needs_parentheses(binary.operator.span(), precedence) {
            parenthesize(binary.span(), &mut edits);
        }

        self.propose_edits(edits);
    }

    /// Proposes a mutant that replaces the logical operator of `binary`, the current node.
    ///
    /// In a chain of one operator, such as `$a || $b || $c`, the new operator joins the two operands next to it:
    /// `$a || $b && $c`. The operator `xor` has no such chain. Parentheses keep the other operands as they are.
    pub fn propose_logical_operator(&mut self, binary: &Binary<'arena>, replacement: BinaryOperator<'arena>) {
        let chain = match binary.lhs {
            Expression::Binary(chain)
                if std::mem::discriminant(&chain.operator) == std::mem::discriminant(&binary.operator)
                    && !matches!(binary.operator, BinaryOperator::LowXor(_)) =>
            {
                chain
            }
            _ => return self.propose_binary_operator(binary, replacement),
        };

        let precedence = replacement.precedence();
        let mut edits = vec![self.replace_token(binary.operator.span(), replacement.as_bytes())];
        for operand in [chain.rhs, binary.rhs] {
            if get_operator_precedence(operand).is_some_and(|operand| operand < precedence) {
                parenthesize(operand.span(), &mut edits);
            }
        }

        if precedence < binary.operator.precedence() {
            parenthesize(chain.rhs.span().join(binary.rhs.span()), &mut edits);
        }

        self.propose_edits(edits);
    }

    /// Proposes a mutant that removes the operator of `unary`, the current node.
    ///
    /// Parentheses keep the place of the operand in its parent as it is.
    pub fn propose_operand(&mut self, unary: &UnaryPrefix<'arena>) {
        let needs_parentheses = get_operator_precedence(unary.operand)
            .is_some_and(|precedence| self.needs_parentheses(unary.span(), precedence));

        self.propose_part(unary.span(), unary.operand, needs_parentheses);
    }

    /// Proposes a mutant that replaces the current node, at `span`, with `expression`, which is a part of it.
    ///
    /// Parentheses keep the place of the expression in the parent of the node as it is.
    pub fn propose_inner_expression(&mut self, span: Span, expression: &Expression<'arena>) {
        if !self.is_valid_replacement(span, expression) {
            return;
        }

        let needs_parentheses = self.needs_parentheses_as_operand(span, expression);

        self.propose_part(span, expression, needs_parentheses);
    }

    /// Proposes a mutant that replaces the current node, at `span`, with an operation of the given precedence.
    pub fn propose_operation(&mut self, span: Span, operation: &[u8], precedence: Precedence) {
        if self.is_written(span) {
            return;
        }

        let is_operand = match self.get_operator() {
            Some(Node::Binary(parent)) if parent.operator.precedence() == precedence => true,
            Some(parent) => is_dereferenced(parent, span),
            None => false,
        };

        if is_operand || self.needs_parentheses(span, precedence) {
            self.propose_operator(span, &[b"(".as_slice(), operation, b")"].concat());
        } else {
            self.propose_operator(span, operation);
        }
    }

    /// Returns the text of an expression, in parentheses where an operator of the given precedence on its left would take
    /// a part of it.
    #[must_use]
    pub fn get_right_operand_text(&self, expression: &Expression<'arena>, precedence: Precedence) -> Vec<u8> {
        self.get_operand_text(expression, needs_grouping(expression, precedence))
    }

    /// Returns the text of an operation on two expressions, in parentheses where the operator binds tighter.
    #[must_use]
    pub fn get_operation_text(
        &self,
        lhs: &Expression<'arena>,
        operator: &BinaryOperator<'arena>,
        rhs: &Expression<'arena>,
    ) -> Vec<u8> {
        let precedence = operator.precedence();
        let is_prefixed = precedence > Precedence::Unary && matches!(lhs, Expression::UnaryPrefix(_));

        let left = self.get_operand_text(lhs, is_prefixed || needs_grouping(lhs, precedence) || is_open_ended(lhs));
        let right = self.get_right_operand_text(rhs, precedence);

        [&left, b" ".as_slice(), operator.as_bytes(), b" ", &right].concat()
    }

    fn propose_part(&mut self, span: Span, part: &Expression<'arena>, needs_parentheses: bool) {
        let before = span.to_end(part.span().start);
        let after = span.from_start(part.span().end);

        if needs_parentheses {
            self.propose_edits(vec![TextEdit::replace(before, "("), TextEdit::replace(after, ")")]);
        } else if after.start == after.end {
            self.propose_operator(before, b"");
        } else {
            self.propose_edits(vec![self.replace_token(before, b""), self.replace_token(after, b"")]);
        }
    }

    /// Proposes a mutant that turns `lhs => rhs`, with `=>` at `arrow`, into `lhs > rhs`.
    ///
    /// The mutant takes the value of `rhs` when `rhs` is a reference.
    pub fn propose_greater_than(&mut self, lhs: &Expression<'arena>, arrow: Span, rhs: &Expression<'arena>) {
        let mut edits = vec![self.replace_token(arrow, b">")];
        let rhs = match rhs {
            Expression::UnaryPrefix(unary) if unary.operator.is_reference() => {
                edits.push(TextEdit::delete(unary.operator.span().to_end(unary.operand.span().start)));

                unary.operand
            }
            rhs => rhs,
        };

        if needs_grouping(lhs, Precedence::Comparison) || is_open_ended(lhs) {
            parenthesize(lhs.span(), &mut edits);
        }

        if needs_grouping(rhs, Precedence::Comparison) {
            parenthesize(rhs.span(), &mut edits);
        }

        self.propose_edits(edits);
    }

    /// Proposes a mutant that swaps the operands of `binary`.
    pub fn propose_swapped_operands(&mut self, binary: &Binary<'arena>) {
        self.propose_swapped_expressions(binary.lhs, binary.rhs, binary.operator.precedence());
    }

    /// Proposes a mutant that swaps `lhs` and `rhs`, operands of operators with the given precedence.
    pub fn propose_swapped_expressions(
        &mut self,
        lhs: &Expression<'arena>,
        rhs: &Expression<'arena>,
        precedence: Precedence,
    ) {
        let first = self.get_operand_text(rhs, needs_grouping(rhs, precedence) || is_open_ended(rhs));
        let second = self.get_operand_text(lhs, needs_grouping(lhs, precedence));

        self.propose_edits(vec![self.replace_token(lhs.span(), &first), self.replace_token(rhs.span(), &second)]);
    }

    /// Proposes a mutant that swaps the values of `conditional`.
    ///
    /// The mutant of `$a ?: $b` is `$a ? $b : $a`.
    pub fn propose_swapped_values(&mut self, conditional: &Conditional<'arena>) {
        let value = conditional.then.unwrap_or(conditional.condition);
        let needs_parentheses = needs_grouping(value, Precedence::ElvisOrConditional) || is_open_ended(value);

        let then = self.get_text(conditional.r#else.span());
        let r#else = self.get_operand_text(value, needs_parentheses);

        let mut edits = vec![self.replace_token(conditional.r#else.span(), &r#else)];
        match conditional.then {
            Some(value) => edits.push(self.replace_token(value.span(), then)),
            None => {
                edits.push(TextEdit::replace(
                    conditional.question_mark.join(conditional.colon),
                    [b"? ".as_slice(), then, b" :"].concat(),
                ));

                if matches!(conditional.condition, Expression::Conditional(_)) {
                    parenthesize(conditional.condition.span(), &mut edits);
                }
            }
        }

        if self.needs_parentheses(conditional.question_mark, Precedence::ElvisOrConditional) {
            parenthesize(conditional.span(), &mut edits);
        }

        self.propose_edits(edits);
    }

    /// Returns the text of an expression with `!` in front of it, in parentheses if `!` binds tighter.
    #[must_use]
    pub fn get_negated_text(&self, expression: &Expression<'arena>) -> Vec<u8> {
        let needs_parentheses = match expression {
            Expression::Binary(binary) => binary.operator.precedence() <= Precedence::Unary,
            Expression::Assignment(_)
            | Expression::Conditional(_)
            | Expression::Pipe(_)
            | Expression::Yield(_)
            | Expression::Throw(_)
            | Expression::Closure(_)
            | Expression::ArrowFunction(_)
            | Expression::Construct(_) => true,
            _ => false,
        };

        [b"!".as_slice(), &self.get_operand_text(expression, needs_parentheses)].concat()
    }

    fn get_operand_text(&self, expression: &Expression<'arena>, needs_parentheses: bool) -> Vec<u8> {
        let text = self.get_text(expression.span());

        if needs_parentheses { [b"(".as_slice(), text, b")"].concat() } else { text.to_vec() }
    }

    /// Determines whether the current node needs parentheses once its operator, at `operator`, has the given precedence.
    #[must_use]
    pub fn needs_parentheses(&self, operator: Span, precedence: Precedence) -> bool {
        let Some(parent) = self.get_operator() else {
            return false;
        };

        match parent {
            Node::Binary(parent) => {
                let parent_precedence = parent.operator.precedence();
                let is_right_operand = operator.is_after(&parent.operator.span());
                if is_right_operand && parent.operator.is_instanceof() {
                    return true;
                }

                parent_precedence > precedence
                    || (parent_precedence == precedence && (is_right_operand || precedence.is_non_associative()))
            }
            Node::Pipe(_) => Precedence::Pipe >= precedence,
            Node::UnaryPrefix(parent) => parent.operator.precedence() > precedence,
            Node::Conditional(parent) => {
                let is_delimited = operator.is_after(&parent.question_mark) && operator.is_before(&parent.colon);

                !is_delimited && Precedence::ElvisOrConditional >= precedence
            }
            _ => false,
        }
    }

    /// Determines whether `expression` needs parentheses in the place of the current node, at `span`, which has none of
    /// its own.
    fn needs_parentheses_as_operand(&self, span: Span, expression: &Expression<'arena>) -> bool {
        let Some(parent) = self.get_operator() else {
            return false;
        };

        if is_dereferencable(expression, parent) {
            return false;
        }

        match parent {
            parent if is_dereferenced(parent, span) => true,
            Node::Binary(_) | Node::Conditional(_) | Node::Pipe(_) | Node::UnaryPrefix(_) => !matches!(
                expression,
                Expression::Instantiation(_) | Expression::AnonymousClass(_) | Expression::Match(_)
            ),
            Node::ArrowFunction(_)
            | Node::Assignment(_)
            | Node::IncludeConstruct(_)
            | Node::IncludeOnceConstruct(_)
            | Node::PrintConstruct(_)
            | Node::RequireConstruct(_)
            | Node::RequireOnceConstruct(_)
            | Node::YieldFrom(_)
            | Node::YieldPair(_)
            | Node::YieldValue(_) => {
                is_open_ended(expression)
                    || get_operator_precedence(expression).is_some_and(|operand| operand <= Precedence::Assignment)
            }
            _ => false,
        }
    }

    /// Returns the closest ancestor that is not a wrapper, where a pair of parentheses is not a wrapper.
    fn get_operator(&self) -> Option<&Node<'ctx, 'arena>> {
        self.ancestors.iter().rev().find(|node| !is_expression_wrapper(node))
    }

    /// Determines whether PHP compiles `expression` in the place of the current node, at `span`.
    fn is_valid_replacement(&self, span: Span, expression: &Expression<'arena>) -> bool {
        let value = unwrap_parenthesized(expression);
        if !is_writable(value) && self.is_written(span) {
            return false;
        }

        let Expression::Literal(literal) = value else {
            return true;
        };

        match self.get_parent() {
            Some(Node::VariadicArrayElement(_)) => false,
            Some(parent) => matches!(literal, Literal::String(_)) || !is_class_reference(&parent, span),
            None => true,
        }
    }

    /// Determines whether the current node, at `span`, is written, or is the base of an element or property that is.
    fn is_written(&self, span: Span) -> bool {
        let mut current = span;
        let mut parents = self.parents();

        while let Some(node) = parents.next() {
            match node {
                Node::ArrayAccess(access) if is_inside(current, access.array.span()) => {}
                Node::PropertyAccess(access) if is_inside(current, access.object.span()) => {}
                Node::NullSafePropertyAccess(access) if is_inside(current, access.object.span()) => {}
                Node::ArrayAppend(_) => {}
                Node::Assignment(assignment) => return is_inside(current, assignment.lhs.span()),
                Node::UnaryPrefix(unary) => {
                    return unary.operator.is_reference() || unary.operator.is_increment_or_decrement();
                }
                Node::UnaryPostfix(_) | Node::Unset(_) => return true,
                Node::PositionalArgument(_) => {
                    return current != span
                        && matches!(
                            parents.next(),
                            Some(Node::FunctionCall(call))
                                if self.is_function_named(call.function, REFERENCE_FUNCTIONS)
                                    && call.argument_list.arguments.first().is_some_and(|argument| {
                                        is_inside(current, argument.span())
                                    })
                        );
                }
                _ => return false,
            }

            current = node.span();
        }

        false
    }

    /// Creates an edit that replaces the text at `span` and keeps it apart from the tokens around it.
    #[must_use]
    pub fn replace_token(&self, span: Span, replacement: &[u8]) -> TextEdit {
        let source = self.source_file.contents.as_ref();
        let range = span.to_range_usize();
        let previous = source[..range.start].last().copied();
        let next = source.get(range.end).copied();

        let first = replacement.first().copied().or(next);
        let last = replacement.last().copied();

        let mut text = Vec::with_capacity(replacement.len() + 2);
        if joins(previous, first) {
            text.push(b' ');
        }

        text.extend_from_slice(replacement);
        if joins(last, next) {
            text.push(b' ');
        }

        TextEdit::replace(span, text)
    }

    pub(crate) fn push_ancestor(&mut self, node: Node<'ctx, 'arena>) {
        self.ancestors.push(node);
    }

    pub(crate) fn pop_ancestor(&mut self) {
        self.ancestors.pop();
    }

    pub(crate) fn take_proposals(&mut self) -> Vec<ProposedEdits> {
        std::mem::take(&mut self.proposals)
    }
}

/// Returns the name of the global function or constant that an identifier falls back to.
pub(crate) fn get_global_name<'arena>(
    resolved_names: &ResolvedNames<'arena>,
    identifier: &Identifier<'arena>,
) -> &'arena [u8] {
    if resolved_names.is_imported(identifier) { resolved_names.get(identifier) } else { identifier.value() }
}

/// Surrounds the text at `span` with parentheses.
pub fn parenthesize(span: Span, edits: &mut Vec<TextEdit>) {
    edits.push(TextEdit::insert(span.start.offset, "("));
    edits.push(TextEdit::insert(span.end.offset, ")"));
}

fn is_wrapper(node: &Node<'_, '_>) -> bool {
    matches!(
        node,
        Node::Expression(_)
            | Node::Parenthesized(_)
            | Node::Literal(_)
            | Node::Statement(_)
            | Node::Argument(_)
            | Node::ArgumentList(_)
            | Node::PartialArgument(_)
            | Node::PartialArgumentList(_)
            | Node::ArrayElement(_)
            | Node::Call(_)
            | Node::PartialApplication(_)
            | Node::Access(_)
            | Node::Construct(_)
            | Node::Yield(_)
            | Node::MatchArm(_)
    )
}

fn is_expression_wrapper(node: &Node<'_, '_>) -> bool {
    matches!(
        node,
        Node::Expression(_)
            | Node::Literal(_)
            | Node::Access(_)
            | Node::Call(_)
            | Node::Construct(_)
            | Node::PartialApplication(_)
            | Node::Yield(_)
    )
}

/// Determines whether the current node, at `span`, is the part of `parent` that an access or a call starts with.
fn is_dereferenced(parent: &Node<'_, '_>, span: Span) -> bool {
    match parent {
        Node::ArrayAccess(access) => is_inside(span, access.array.span()),
        Node::ArrayAppend(_)
        | Node::ClassConstantAccess(_)
        | Node::Clone(_)
        | Node::FunctionCall(_)
        | Node::FunctionPartialApplication(_)
        | Node::MethodCall(_)
        | Node::MethodPartialApplication(_)
        | Node::NullSafeMethodCall(_)
        | Node::NullSafePropertyAccess(_)
        | Node::PropertyAccess(_)
        | Node::StaticMethodCall(_)
        | Node::StaticMethodPartialApplication(_)
        | Node::StaticPropertyAccess(_) => true,
        _ => false,
    }
}

/// Determines whether `parent` takes the class to use from the current node, at `span`.
fn is_class_reference(parent: &Node<'_, '_>, span: Span) -> bool {
    match parent {
        Node::ClassConstantAccess(access) => is_inside(span, access.class.span()),
        Node::StaticMethodCall(call) => is_inside(span, call.class.span()),
        Node::StaticMethodPartialApplication(call) => is_inside(span, call.class.span()),
        Node::StaticPropertyAccess(access) => is_inside(span, access.class.span()),
        Node::Instantiation(instantiation) => is_inside(span, instantiation.class.span()),
        Node::Binary(binary) => binary.operator.is_instanceof() && is_inside(span, binary.rhs.span()),
        _ => false,
    }
}

/// Determines whether an element or property of the expression can be written.
fn is_writable(expression: &Expression<'_>) -> bool {
    match unwrap_parenthesized(expression) {
        Expression::Variable(_) | Expression::Call(_) | Expression::Access(Access::StaticProperty(_)) => true,
        Expression::Access(Access::Property(access)) => is_writable(access.object),
        Expression::ArrayAccess(access) => is_writable(access.array),
        _ => false,
    }
}

const fn is_inside(span: Span, outer: Span) -> bool {
    outer.start.offset <= span.start.offset && span.end.offset <= outer.end.offset
}

/// Determines whether the expression keeps its meaning in the place of an operand of `parent`.
const fn is_dereferencable(expression: &Expression<'_>, parent: &Node<'_, '_>) -> bool {
    let is_callee = matches!(parent, Node::FunctionCall(_) | Node::FunctionPartialApplication(_));
    let is_class = matches!(
        parent,
        Node::ClassConstantAccess(_)
            | Node::StaticMethodCall(_)
            | Node::StaticMethodPartialApplication(_)
            | Node::StaticPropertyAccess(_)
    );
    let is_accessed = matches!(
        parent,
        Node::ArrayAccess(_)
            | Node::ArrayAppend(_)
            | Node::MethodCall(_)
            | Node::MethodPartialApplication(_)
            | Node::NullSafeMethodCall(_)
            | Node::NullSafePropertyAccess(_)
            | Node::PropertyAccess(_)
    );

    match expression {
        Expression::Access(_) => !is_callee,
        Expression::ConstantAccess(_)
        | Expression::MagicConstant(_)
        | Expression::Literal(Literal::True(_) | Literal::False(_) | Literal::Null(_)) => !is_callee && !is_class,
        Expression::CompositeString(CompositeString::Document(_) | CompositeString::ShellExecute(_))
        | Expression::Literal(Literal::Integer(_) | Literal::Float(_)) => !is_callee && !is_class && !is_accessed,
        Expression::Array(_)
        | Expression::ArrayAccess(_)
        | Expression::Call(_)
        | Expression::CompositeString(CompositeString::Interpolated(_))
        | Expression::LegacyArray(_)
        | Expression::Literal(Literal::String(_))
        | Expression::Parenthesized(_)
        | Expression::PartialApplication(_)
        | Expression::Variable(_) => true,
        _ => false,
    }
}

/// Determines whether an operand needs parentheses beside an operator with the given precedence that does not associate.
fn needs_grouping(operand: &Expression<'_>, precedence: Precedence) -> bool {
    get_operator_precedence(operand).is_some_and(|operand| operand <= precedence)
}

/// Determines whether an operator that follows the expression would become part of it.
fn is_open_ended(expression: &Expression<'_>) -> bool {
    match expression {
        Expression::Assignment(_)
        | Expression::ArrowFunction(_)
        | Expression::Throw(_)
        | Expression::Yield(_)
        | Expression::Construct(
            Construct::Include(_)
            | Construct::IncludeOnce(_)
            | Construct::Require(_)
            | Construct::RequireOnce(_)
            | Construct::Print(_),
        ) => true,
        Expression::Binary(binary) => is_open_ended(binary.rhs),
        Expression::Pipe(pipe) => is_open_ended(pipe.callable),
        Expression::Conditional(conditional) => is_open_ended(conditional.r#else),
        Expression::UnaryPrefix(unary) => is_open_ended(unary.operand),
        Expression::Clone(clone) => is_open_ended(clone.object),
        _ => false,
    }
}

fn get_operator_precedence(expression: &Expression<'_>) -> Option<Precedence> {
    match expression {
        Expression::Binary(binary) => Some(binary.operator.precedence()),
        Expression::Pipe(_) => Some(Precedence::Pipe),
        Expression::Conditional(_) => Some(Precedence::ElvisOrConditional),
        _ => None,
    }
}

/// Determines whether two adjacent bytes would become part of the same token, or start a comment.
fn joins(left: Option<u8>, right: Option<u8>) -> bool {
    let (Some(left), Some(right)) = (left, right) else {
        return false;
    };

    match right {
        b'+' | b'-' | b'<' | b'&' => left == right,
        b'/' | b'*' => left == b'/',
        b'.' => left == b'.' || left.is_ascii_digit(),
        b'0'..=b'9' if left == b'.' => true,
        b'\\' => is_name_byte(left),
        _ => is_name_byte(left) && is_name_byte(right),
    }
}

fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 0x80
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use mago_allocator::LocalArena;
    use mago_database::file::FileId;
    use mago_syntax::cst::Expression;
    use mago_syntax::cst::Statement;
    use mago_syntax::cst::UnaryPrefixOperator;
    use mago_syntax::cst::Variable;
    use mago_syntax::parser::parse_file_content;

    use crate::registry::MutatorRegistry;
    use crate::tests::apply;
    use crate::tests::generate_with;
    use crate::tests::registry_of;

    const BINARY_OPERATORS: &[&str] = &[
        "+", "-", "*", "/", "%", "**", "&", "|", "^", "<<", ">>", "??", "==", "!=", "===", "!==", "<>", "<", "<=", ">",
        ">=", "<=>", ".", "&&", "||", "and", "or", "xor", "|>", "=", "+=", "? $t :", "?:",
    ];

    const PREFIXES: &[&str] = &["", "-", "+", "!", "@", "++", "--", "(int)"];

    /// Collects the operands of nested logical operators, from left to right.
    fn collect_operands<'arena>(
        expression: &'arena Expression<'arena>,
        operands: &mut Vec<&'arena Expression<'arena>>,
    ) {
        match expression {
            Expression::Parenthesized(node) => collect_operands(node.expression, operands),
            Expression::Binary(node) if node.operator.is_logical() => {
                collect_operands(node.lhs, operands);
                collect_operands(node.rhs, operands);
            }
            other => operands.push(other),
        }
    }

    /// Prints the tree of an expression, with a placeholder for each binary operator, and without parentheses and hidden
    /// operators. With `is_flat`, the operands of nested logical operators are one list.
    fn shape(expression: &Expression<'_>, is_hidden: fn(&UnaryPrefixOperator<'_>) -> bool, is_flat: bool) -> String {
        match expression {
            Expression::Parenthesized(node) => shape(node.expression, is_hidden, is_flat),
            Expression::Binary(node) if is_flat && node.operator.is_logical() => {
                let mut operands = Vec::new();
                collect_operands(expression, &mut operands);

                let shapes: Vec<_> = operands.into_iter().map(|operand| shape(operand, is_hidden, is_flat)).collect();

                format!("{{{}}}", shapes.join(" "))
            }
            Expression::Binary(node) => {
                format!("({} # {})", shape(node.lhs, is_hidden, is_flat), shape(node.rhs, is_hidden, is_flat))
            }
            Expression::Assignment(node) => {
                format!("({} # {})", shape(node.lhs, is_hidden, is_flat), shape(node.rhs, is_hidden, is_flat))
            }
            Expression::Pipe(node) => {
                format!("({} |> {})", shape(node.input, is_hidden, is_flat), shape(node.callable, is_hidden, is_flat))
            }
            Expression::UnaryPrefix(node) if is_hidden(&node.operator) => shape(node.operand, is_hidden, is_flat),
            Expression::UnaryPrefix(node) if node.operator.is_increment_or_decrement() => {
                format!("(## {})", shape(node.operand, is_hidden, is_flat))
            }
            Expression::UnaryPrefix(node) => {
                format!(
                    "({} {})",
                    String::from_utf8_lossy(node.operator.as_bytes()),
                    shape(node.operand, is_hidden, is_flat)
                )
            }
            Expression::UnaryPostfix(node) => format!("({} ##)", shape(node.operand, is_hidden, is_flat)),
            Expression::Conditional(node) => {
                format!(
                    "({} ? {} : {})",
                    shape(node.condition, is_hidden, is_flat),
                    node.then.map(|then| shape(then, is_hidden, is_flat)).unwrap_or_default(),
                    shape(node.r#else, is_hidden, is_flat)
                )
            }
            Expression::Clone(node) => format!("(clone {})", shape(node.object, is_hidden, is_flat)),
            Expression::Variable(Variable::Direct(variable)) => String::from_utf8_lossy(variable.name).into_owned(),
            other => panic!("Unexpected expression: {other:?}"),
        }
    }

    fn shape_of_source(code: &str, is_hidden: fn(&UnaryPrefixOperator<'_>) -> bool, is_flat: bool) -> Option<String> {
        let arena = LocalArena::new();
        let program = parse_file_content(&arena, FileId::zero(), code.as_bytes());
        if program.has_errors() {
            return None;
        }

        program.statements.iter().find_map(|statement| match statement {
            Statement::Expression(statement) => Some(shape(statement.expression, is_hidden, is_flat)),
            _ => None,
        })
    }

    fn assert_grouping(
        registry: &MutatorRegistry,
        code: &str,
        is_hidden: fn(&UnaryPrefixOperator<'_>) -> bool,
    ) -> usize {
        assert_shapes(registry, code, is_hidden, false)
    }

    /// Asserts that each mutant of `code` has the shape of `code`, and returns the number of mutants.
    fn assert_shapes(
        registry: &MutatorRegistry,
        code: &str,
        is_hidden: fn(&UnaryPrefixOperator<'_>) -> bool,
        is_flat: bool,
    ) -> usize {
        let Some(expected) = shape_of_source(code, is_hidden, is_flat) else {
            return 0;
        };

        let result = generate_with(registry, "test.php", code);
        assert_eq!(result.dropped, 0, "`{code}` has invalid mutants");

        let sources = apply(code, &result);
        for source in &sources {
            assert_eq!(
                shape_of_source(source, is_hidden, is_flat).as_ref(),
                Some(&expected),
                "`{code}` became `{source}`"
            );
        }

        sources.len()
    }

    fn operator_registry() -> MutatorRegistry {
        registry_of(&[
            "swap-arithmetic-operator",
            "swap-bitwise-operator",
            "shift-comparison-boundary",
            "negate-comparison",
        ])
    }

    #[test]
    fn every_swapped_logical_operator_keeps_the_other_operands() {
        let registry = registry_of(&["swap-logical-operator"]);
        let mut mutants = 0;

        for first in BINARY_OPERATORS {
            for second in BINARY_OPERATORS {
                for third in BINARY_OPERATORS {
                    let code = format!("<?php $a {first} $b {second} $c {third} $d;");

                    mutants += assert_shapes(&registry, &code, |_| false, true);
                }

                for prefix in PREFIXES {
                    let code = format!("<?php {prefix}$a {first} {prefix}$b {second} $c;");

                    mutants += assert_shapes(&registry, &code, |_| false, true);
                }
            }
        }

        assert!(mutants > 5_000, "Only {mutants} mutants were checked");
    }

    #[test]
    fn every_mutant_of_nested_operators_keeps_the_grouping() {
        let registry = operator_registry();
        let mut mutants = 0;

        for first in BINARY_OPERATORS {
            for second in BINARY_OPERATORS {
                for third in BINARY_OPERATORS {
                    mutants +=
                        assert_grouping(&registry, &format!("<?php $a {first} $b {second} $c {third} $d;"), |_| false);
                }

                for prefix in PREFIXES {
                    mutants += assert_grouping(
                        &registry,
                        &format!("<?php {prefix}$a {first} {prefix}$b {second} $c;"),
                        |_| false,
                    );
                }
            }
        }

        assert!(mutants > 10_000, "Only {mutants} mutants were checked");
    }

    #[test]
    fn every_mutant_of_adjacent_tokens_keeps_the_grouping() {
        let registry = operator_registry();
        let mut mutants = 0;

        for operator in
            BINARY_OPERATORS.iter().filter(|operator| !operator.starts_with(|c: char| c.is_ascii_alphabetic()))
        {
            for prefix in PREFIXES {
                for postfix in ["", "++", "--"] {
                    for comment in ["", "/**/"] {
                        let left: Cow<'_, str> = format!("{prefix}$a{postfix}").into();

                        mutants +=
                            assert_grouping(&registry, &format!("<?php {left}{operator}{comment}{prefix}$b;"), |_| {
                                false
                            });
                        mutants +=
                            assert_grouping(&registry, &format!("<?php {left}{comment}{operator}{prefix}$b;"), |_| {
                                false
                            });
                    }
                }
            }
        }

        assert!(mutants > 500, "Only {mutants} mutants were checked");
    }

    #[test]
    fn every_added_or_removed_prefix_keeps_the_grouping() {
        let registry = registry_of(&[
            "negate-logical-operand",
            "negate-logical-chain",
            "negate-instanceof",
            "remove-logical-not",
            "remove-cast",
            "remove-bitwise-not",
        ]);

        let operators = || BINARY_OPERATORS.iter().chain(&["instanceof"]);
        let mut mutants = 0;

        for first in operators() {
            for second in operators() {
                for third in ["&&", "||", "**", "*", "instanceof", "="] {
                    for prefix in ["", "!", "!!", "~", "(int)", "-!", "!-", "(int)!", "!(int)", "@", "clone "] {
                        let code = format!("<?php $x = ($a {first} {prefix}$b {second} {prefix}$c {third} $d);");

                        mutants += assert_grouping(&registry, &code, |operator| {
                            operator.is_not()
                                || operator.is_cast()
                                || matches!(operator, UnaryPrefixOperator::BitwiseNot(_))
                        });
                    }
                }
            }
        }

        assert!(mutants > 10_000, "Only {mutants} mutants were checked");
    }

    /// Asserts that the only mutant of a pair of operands has the expected operands, and returns whether the pair is valid.
    fn assert_operands(registry: &MutatorRegistry, code: &str, operands: [&str; 2], is_swapped: bool) -> bool {
        let shape = |code: &str| shape_of_source(&format!("<?php {code};"), |_| false, false);
        let [Some(left), Some(right)] = operands.map(shape) else {
            return false;
        };

        let expected = if is_swapped { format!("({right} # {left})") } else { format!("({left} # {right})") };
        let result = generate_with(registry, "test.php", code);
        let sources = apply(code, &result);
        let [source] = sources.as_slice() else {
            panic!("Expected one mutant of `{code}`, found {sources:?}");
        };

        let expression = source
            .trim_start_matches("<?php yield")
            .trim_start_matches("<?php $x =")
            .trim_start_matches("<?php")
            .trim_end_matches(';');
        assert_eq!(shape(expression), Some(expected), "`{code}` became `{source}`");

        true
    }

    #[test]
    fn every_pair_becomes_one_comparison() {
        let registry = registry_of(&["replace-double-arrow"]);
        let mut mutants = 0;

        for first in BINARY_OPERATORS.iter().filter(|operator| **operator != "? $t :") {
            for second in BINARY_OPERATORS {
                for prefix in PREFIXES {
                    let (left, right) = (format!("{prefix}$a {first} $b"), format!("$c {second} {prefix}$d"));
                    let code = format!("<?php yield {left} => {right};");
                    if shape_of_source(&format!("<?php {left};"), |_| false, false).is_none()
                        || shape_of_source(&format!("<?php {right};"), |_| false, false).is_none()
                        || is_low_precedence(first)
                        || is_low_precedence(second)
                    {
                        continue;
                    }

                    mutants += usize::from(assert_operands(&registry, &code, [&left, &right], false));
                }
            }
        }

        assert!(mutants > 3_000, "Only {mutants} mutants were checked");
    }

    #[test]
    fn swapped_operands_keep_their_grouping() {
        for (mutator, operator, expected_mutants) in [
            ("swap-spaceship-operands", "<=>", 500),
            ("swap-concat-operands", ".", 500),
            ("swap-coalesce-operands", "??", 500),
        ] {
            let registry = registry_of(&[mutator]);
            let mut mutants = 0;

            for first in BINARY_OPERATORS {
                for second in BINARY_OPERATORS {
                    for prefix in PREFIXES {
                        let (left, right) = (format!("{prefix}$a {first} $b"), format!("$c {second} {prefix}$d"));
                        let code = format!("<?php $x = {left} {operator} {right};");
                        let shape = |code: &str| shape_of_source(&format!("<?php {code};"), |_| false, false);
                        let (Some(left_shape), Some(right_shape)) = (shape(&left), shape(&right)) else {
                            continue;
                        };

                        if shape_of_source(&code, |_| false, false)
                            != Some(format!("($x # ({left_shape} # {right_shape}))"))
                            || *first == operator
                            || *second == operator
                        {
                            continue;
                        }

                        mutants += usize::from(assert_operands(&registry, &code, [&left, &right], true));
                    }
                }
            }

            assert!(mutants > expected_mutants, "Only {mutants} mutants of `{mutator}` were checked");
        }
    }

    fn assert_only_mutant(registry: &MutatorRegistry, code: &str, expected: &str) -> usize {
        let shape = |code: &str| shape_of_source(code, |_| false, false);
        let (Some(expected), false) = (shape(expected), parse_errors(code)) else {
            return 0;
        };

        let sources = apply(code, &generate_with(registry, "test.php", code));
        let [source] = sources.as_slice() else {
            panic!("Expected one mutant of `{code}`, found {sources:?}");
        };

        assert_eq!(shape(source), Some(expected), "`{code}` became `{source}`");

        1
    }

    fn parse_errors(code: &str) -> bool {
        parse_file_content(&LocalArena::new(), FileId::zero(), code.as_bytes()).has_errors()
    }

    #[test]
    fn a_value_in_the_place_of_its_node_keeps_its_grouping() {
        let registry = registry_of(&["unwrap-spread-array"]);
        let mut mutants = 0;

        for first in BINARY_OPERATORS {
            for second in BINARY_OPERATORS {
                for third in BINARY_OPERATORS.iter().filter(|operator| !matches!(**operator, "=" | "+=")) {
                    for prefix in PREFIXES {
                        mutants += assert_only_mutant(
                            &registry,
                            &format!("<?php $a {first} [...{prefix}$b {second} $c] {third} $d;"),
                            &format!("<?php $a {first} ({prefix}$b {second} $c) {third} $d;"),
                        );
                    }
                }
            }
        }

        assert!(mutants > 10_000, "Only {mutants} mutants were checked");
    }

    #[test]
    fn swapped_values_keep_their_grouping() {
        let registry = registry_of(&["swap-ternary-branches"]);
        let operators =
            || BINARY_OPERATORS.iter().filter(|operator| !operator.contains('?') && !is_low_precedence(operator));
        let mut mutants = 0;

        for first in operators() {
            for second in BINARY_OPERATORS.iter().filter(|operator| !operator.contains(':')) {
                for third in operators() {
                    let (condition, then, r#else) =
                        (format!("($a {first} $b)"), format!("$c {second} $d"), format!("$a {third} $b"));

                    mutants += assert_only_mutant(
                        &registry,
                        &format!("<?php {condition} ? {then} : {else};"),
                        &format!("<?php {condition} ? ({else}) : ({then});"),
                    );
                }
            }
        }

        assert!(mutants > 10_000, "Only {mutants} mutants were checked");
    }

    fn is_low_precedence(operator: &str) -> bool {
        matches!(operator, "and" | "or" | "xor")
    }
}
