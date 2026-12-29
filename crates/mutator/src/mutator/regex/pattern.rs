use std::ops::Range;

use mago_span::Span;
use mago_syntax::cst::ArrayElement;
use mago_syntax::cst::Expression;
use mago_syntax::cst::FunctionCall;
use mago_syntax::cst::Literal;
use mago_syntax::cst::LiteralString;
use mago_syntax::cst::LiteralStringKind;
use mago_text_edit::TextEdit;

use crate::context::MutationContext;
use crate::mutator::utils::get_argument;
use crate::mutator::utils::unwrap_parenthesized;

/// The largest number of mutants that a mutator makes of one pattern.
pub(super) const LIMIT: usize = 5;

/// The functions that take one pattern.
const PATTERN_FUNCTIONS: &[&str] = &["preg_grep", "preg_match", "preg_match_all", "preg_split"];

/// The functions that take one pattern, or an array of patterns.
const PATTERN_LIST_FUNCTIONS: &[&str] = &["preg_filter", "preg_replace", "preg_replace_callback"];

/// The function that takes an array with a pattern in each key.
const PATTERN_KEY_FUNCTION: &str = "preg_replace_callback_array";

const MODIFIERS: &[u8] = b"ADJSUXimnrsux";

/// A regular expression, with its delimiters and flags, in a string literal.
#[derive(Debug)]
pub(super) struct Pattern {
    text: Vec<u8>,
    /// The place of each byte of the text in the content of the literal.
    places: Vec<Range<usize>>,
    /// The part of the source between the quotes.
    content: Span,
    is_double_quoted: bool,
    /// The part of the text between the delimiters.
    body: Range<usize>,
}

/// The parts of a regular expression, by their places in the body.
#[derive(Debug)]
pub(super) struct Syntax {
    pub(super) tokens: Vec<Token>,
    /// The names of the groups.
    pub(super) names: Vec<Vec<u8>>,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Token {
    pub(super) kind: TokenKind,
    start: usize,
    end: usize,
    /// The number of groups around the token.
    depth: usize,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(super) enum TokenKind {
    /// The anchor `^` or `\A`.
    Start,
    /// The anchor `$`, `\Z`, or `\z`.
    End,
    /// A character, an escape sequence, or a character class.
    Element,
    Quantifier,
    Bar,
    Open,
    Close,
    /// Options for the rest of a group, such as `(?i)`.
    Options,
    /// A comment, or white space that the flag `x` allows.
    Ignored,
}

enum Opening {
    Group(usize),
    /// A call of a group, or a reference to one, such as `(?&name)` or `(?1)`.
    Element(usize),
    Options(usize),
    Comment(usize),
}

impl Pattern {
    fn new(ctx: &MutationContext<'_, '_>, literal: &LiteralString<'_>) -> Option<Self> {
        let quote = if matches!(literal.raw, [b'b' | b'B', ..]) { 2 } else { 1 };
        let content = Span::new(literal.span.file_id, literal.span.start.forward(quote), literal.span.end.backward(1));
        let is_double_quoted = matches!(literal.kind, LiteralStringKind::DoubleQuoted);

        let (text, places): (Vec<_>, Vec<_>) = decode(ctx.get_text(content), is_double_quoted)?.into_iter().unzip();
        if literal.value != Some(text.as_slice()) {
            return None;
        }

        let body = get_body(&text)?;
        let is_modifier = |byte: &u8| MODIFIERS.contains(byte) || matches!(byte, b' ' | b'\n' | b'\r');

        text[body.end + 1..].iter().all(is_modifier).then_some(Self { text, places, content, is_double_quoted, body })
    }

    pub(super) fn get_body(&self) -> &[u8] {
        &self.text[self.body.clone()]
    }

    pub(super) fn get_flags(&self) -> &[u8] {
        &self.text[self.body.end + 1..]
    }

    pub(super) fn has_flag(&self, flag: u8) -> bool {
        self.get_flags().contains(&flag)
    }

    /// Returns the parts of the body, or `None` for syntax that is rare and hard to read, such as `\Q...\E`, verbs,
    /// conditions, and recursion.
    pub(super) fn get_syntax(&self) -> Option<Syntax> {
        Syntax::parse(self.get_body(), self.get_flags())
    }

    /// Proposes a mutant without a flag.
    pub(super) fn propose_flag_removal(&self, ctx: &mut MutationContext<'_, '_>, flag: u8) {
        let removed: Vec<_> = (self.body.end + 1..self.text.len())
            .filter(|index| self.text[*index] == flag)
            .map(|index| index..index + 1)
            .collect();

        self.propose_removal(ctx, &removed);
    }

    /// Proposes a mutant without a part of the body, unless the parts beside it would get another meaning.
    pub(super) fn propose_part_removal(&self, ctx: &mut MutationContext<'_, '_>, syntax: &Syntax, part: &Range<usize>) {
        let body = self.get_body();
        let rest = [&body[..part.start], &body[part.end..]].concat();
        let Some(other) = Syntax::parse(&rest, self.get_flags()) else {
            return;
        };

        let kept = syntax.tokens.iter().filter(|token| token.end <= part.start || part.end <= token.start);
        if kept.map(|token| &body[token.range()]).eq(other.tokens.iter().map(|token| &rest[token.range()])) {
            let removed = self.body.start + part.start..self.body.start + part.end;

            self.propose_removal(ctx, std::slice::from_ref(&removed));
        }
    }

    /// Proposes a mutant without some bytes of the text, if PHP reads the other bytes as before.
    fn propose_removal(&self, ctx: &mut MutationContext<'_, '_>, removed: &[Range<usize>]) {
        let content = ctx.get_text(self.content);
        let mut source = Vec::with_capacity(content.len());
        let mut text = Vec::with_capacity(self.text.len());
        let mut body_length = 0;
        for (index, place) in self.places.iter().enumerate() {
            if !removed.iter().any(|range| range.contains(&index)) {
                source.extend_from_slice(&content[place.clone()]);
                text.push(self.text[index]);
                body_length += usize::from(self.body.contains(&index));
            }
        }

        let is_kept = decode(&source, self.is_double_quoted)
            .is_some_and(|bytes| bytes.iter().map(|(byte, _)| byte).eq(&text))
            && get_body(&text) == Some(self.body.start..self.body.start + body_length);

        if is_kept {
            let get_position = |offset: usize| self.content.start.forward(offset as u32);
            let edits = removed.iter().map(|range| {
                TextEdit::delete(Span::new(
                    self.content.file_id,
                    get_position(self.places[range.start].start),
                    get_position(self.places[range.end - 1].end),
                ))
            });

            ctx.propose_edits(edits.collect());
        }
    }
}

impl Syntax {
    fn parse(body: &[u8], flags: &[u8]) -> Option<Self> {
        let is_extended = flags.contains(&b'x');
        let is_utf8 = flags.contains(&b'u');

        let mut tokens: Vec<Token> = Vec::new();
        let mut names = Vec::new();
        let mut open = Vec::new();
        let mut is_repeatable = false;
        let mut index = 0;

        while let Some(&byte) = body.get(index) {
            let start = index;
            index += 1;

            let mut depth = open.len();
            let kind = match byte {
                b'\\' => {
                    index = skip_escape(body, index)?;

                    match body[start + 1] {
                        b'A' => TokenKind::Start,
                        b'Z' | b'z' => TokenKind::End,
                        _ => TokenKind::Element,
                    }
                }
                b'[' => {
                    index = skip_class(body, index)?;

                    TokenKind::Element
                }
                b'(' => match get_opening(body, index)? {
                    Opening::Group(content) => {
                        index = content;
                        open.push(start..content);

                        TokenKind::Open
                    }
                    Opening::Element(end) => {
                        index = end;

                        TokenKind::Element
                    }
                    Opening::Options(end) => {
                        index = end;

                        TokenKind::Options
                    }
                    Opening::Comment(end) => {
                        index = end;

                        TokenKind::Ignored
                    }
                },
                b')' => {
                    let opening = open.pop()?;
                    depth -= 1;
                    names.extend(get_name(&body[opening]));

                    TokenKind::Close
                }
                b'|' => TokenKind::Bar,
                b'^' => TokenKind::Start,
                b'$' => TokenKind::End,
                b'#' if is_extended => {
                    index = body[index..]
                        .iter()
                        .position(|byte| *byte == b'\n')
                        .map_or(body.len(), |line| index + line + 1);

                    TokenKind::Ignored
                }
                byte if is_extended && is_space(byte) => TokenKind::Ignored,
                b'*' | b'+' | b'?' => TokenKind::Quantifier,
                b'{' => {
                    index = skip_limits(body, start)?;

                    if index == start + 1 { TokenKind::Element } else { TokenKind::Quantifier }
                }
                0x80..=0xBF if is_utf8 => {
                    tokens.last_mut()?.end = index;

                    continue;
                }
                _ => TokenKind::Element,
            };

            if kind == TokenKind::Quantifier {
                index += usize::from(matches!(body.get(index), Some(b'?' | b'+')));
                if !is_repeatable {
                    return None;
                }
            }

            if kind != TokenKind::Ignored {
                is_repeatable = matches!(kind, TokenKind::Element | TokenKind::Close);
            }

            tokens.push(Token { kind, start, end: index, depth });
        }

        open.is_empty().then_some(Self { tokens, names })
    }

    /// Returns the index of the closest token before another one that is not ignored.
    pub(super) fn get_previous(&self, index: usize) -> Option<usize> {
        self.tokens[..index].iter().rposition(|token| token.kind != TokenKind::Ignored)
    }

    /// Returns the index of the closest token after another one that is not ignored.
    pub(super) fn get_next(&self, index: usize) -> Option<usize> {
        let next = index + 1;

        self.tokens[next..].iter().position(|token| token.kind != TokenKind::Ignored).map(|index| next + index)
    }

    /// Determines whether a token is the first one of an alternative of the whole pattern.
    pub(super) fn is_first(&self, index: usize) -> bool {
        self.tokens[index].depth == 0
            && self.get_previous(index).is_none_or(|index| self.tokens[index].kind == TokenKind::Bar)
    }

    /// Determines whether a token is the last one of an alternative of the whole pattern.
    pub(super) fn is_last(&self, index: usize) -> bool {
        self.tokens[index].depth == 0
            && self.get_next(index).is_none_or(|index| self.tokens[index].kind == TokenKind::Bar)
    }
}

impl Token {
    pub(super) const fn is_outside_groups(&self) -> bool {
        self.depth == 0
    }

    pub(super) const fn range(&self) -> Range<usize> {
        self.start..self.end
    }
}

/// Returns the name in the opening of a group, such as `(?<name>`.
fn get_name(opening: &[u8]) -> Option<Vec<u8>> {
    let is_named = matches!(opening, [b'(', b'?', b'P' | b'<' | b'\'', _, _, ..]);

    is_named
        .then(|| opening[..opening.len() - 1].rsplit(|byte| matches!(byte, b'<' | b'\'')).next())
        .flatten()
        .map(<[u8]>::to_vec)
}

/// Returns the patterns that a call of a `preg_*` function has as string literals.
pub(super) fn get_patterns<'arena>(ctx: &MutationContext<'_, 'arena>, call: &FunctionCall<'arena>) -> Vec<Pattern> {
    let is_in_keys = ctx.is_function_named(call.function, &[PATTERN_KEY_FUNCTION]);
    let accepts_array = is_in_keys || ctx.is_function_named(call.function, PATTERN_LIST_FUNCTIONS);
    if !accepts_array && !ctx.is_function_named(call.function, PATTERN_FUNCTIONS) {
        return Vec::new();
    }

    let Some(argument) = get_argument(&call.argument_list, 0, "pattern").map(unwrap_parenthesized) else {
        return Vec::new();
    };

    let elements = match argument {
        Expression::Array(array) if accepts_array => &array.elements,
        Expression::LegacyArray(array) if accepts_array => &array.elements,
        argument if !is_in_keys => return get_pattern(ctx, argument).into_iter().collect(),
        _ => return Vec::new(),
    };

    elements
        .iter()
        .filter_map(|element| match element {
            ArrayElement::KeyValue(element) if is_in_keys => get_pattern(ctx, element.key),
            ArrayElement::KeyValue(element) => get_pattern(ctx, element.value),
            ArrayElement::Value(element) if !is_in_keys => get_pattern(ctx, element.value),
            _ => None,
        })
        .collect()
}

/// Determines whether a call only tests which strings have a match, and does not give the text of the match.
pub(super) fn is_test<'arena>(ctx: &MutationContext<'_, 'arena>, call: &FunctionCall<'arena>) -> bool {
    let arguments = &call.argument_list.arguments;

    ctx.is_function_named(call.function, &["preg_grep"])
        || (ctx.is_function_named(call.function, &["preg_match"])
            && arguments.len() == 2
            && get_argument(&call.argument_list, 1, "subject").is_some())
}

fn get_pattern(ctx: &MutationContext<'_, '_>, expression: &Expression<'_>) -> Option<Pattern> {
    match unwrap_parenthesized(expression) {
        Expression::Literal(Literal::String(literal)) => Pattern::new(ctx, literal),
        _ => None,
    }
}

/// Returns the bytes of a string with the place of each one in the content of its literal.
///
/// Returns `None` if the content ends the literal, has a variable, or has a character by its number, such as `\u{e9}`.
fn decode(content: &[u8], is_double_quoted: bool) -> Option<Vec<(u8, Range<usize>)>> {
    let mut bytes = Vec::with_capacity(content.len());
    let mut index = 0;
    while let Some(&byte) = content.get(index) {
        let next = content.get(index + 1).copied();
        let (value, length) = match byte {
            b'\\' if is_double_quoted => decode_escape(&content[index + 1..])?,
            b'\\' => match next? {
                next @ (b'\\' | b'\'') => (next, 2),
                _ => (byte, 1),
            },
            b'$' if is_double_quoted && next.is_some_and(|next| next == b'{' || is_name_start(next)) => return None,
            b'{' if is_double_quoted && next == Some(b'$') => return None,
            _ => (byte, 1),
        };

        bytes.push((value, index..index + length));
        index += length;
    }

    Some(bytes)
}

/// Returns the byte that an escape sequence of a string in double quotes gives, and the length of the sequence.
///
/// `text` is the text after the backslash.
fn decode_escape(text: &[u8]) -> Option<(u8, usize)> {
    let count = |text: &[u8], is_digit: fn(&u8) -> bool, limit: usize| {
        text.iter().take(limit).take_while(|byte| is_digit(byte)).count()
    };
    let decode = |digits: &[u8], radix: u32| {
        let number = digits.iter().filter_map(|digit| char::from(*digit).to_digit(radix));

        number.fold(0u8, |value, digit| value.wrapping_mul(radix as u8).wrapping_add(digit as u8))
    };

    Some(match *text.first()? {
        byte @ (b'\\' | b'$' | b'"') => (byte, 2),
        b'n' => (b'\n', 2),
        b't' => (b'\t', 2),
        b'r' => (b'\r', 2),
        b'v' => (0x0B, 2),
        b'e' => (0x1B, 2),
        b'f' => (0x0C, 2),
        b'0'..=b'7' => {
            let length = count(text, |byte| matches!(byte, b'0'..=b'7'), 3);

            (decode(&text[..length], 8), length + 1)
        }
        b'x' | b'X' if text.get(1).is_some_and(u8::is_ascii_hexdigit) => {
            let length = count(&text[1..], u8::is_ascii_hexdigit, 2);

            (decode(&text[1..=length], 16), length + 2)
        }
        b'u' if text.get(1) == Some(&b'{') => return None,
        _ => (b'\\', 1),
    })
}

/// Returns the part of a regular expression between its delimiters.
fn get_body(text: &[u8]) -> Option<Range<usize>> {
    let start = text.iter().position(|byte| !is_space(*byte))?;
    let opening = text[start];
    if opening.is_ascii_alphanumeric() || matches!(opening, b'\\' | 0) {
        return None;
    }

    let closing = match opening {
        b'(' => b')',
        b'[' => b']',
        b'{' => b'}',
        b'<' => b'>',
        opening => opening,
    };

    let mut depth = 0;
    let mut index = start + 1;
    loop {
        match *text.get(index)? {
            b'\\' => index += 1,
            byte if byte == closing => {
                if depth == 0 {
                    return Some(start + 1..index);
                }

                depth -= 1;
            }
            byte if byte == opening => depth += 1,
            _ => {}
        }

        index += 1;
    }
}

const fn is_space(byte: u8) -> bool {
    byte.is_ascii_whitespace() || byte == 0x0B
}

const fn is_name_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_' || byte >= 0x80
}

/// Returns the end of the limits, such as `{2,}`, at `start`, or the next place if the brace there is a plain character.
///
/// Returns `None` for limits that only some versions of PCRE know, such as `{,3}`.
fn skip_limits(body: &[u8], start: usize) -> Option<usize> {
    let Some(length) = body[start..].iter().position(|byte| *byte == b'}') else {
        return Some(start + 1);
    };

    let limits = &body[start + 1..start + length];
    let is_like_limits = limits.iter().any(u8::is_ascii_digit)
        && limits.iter().all(|byte| byte.is_ascii_digit() || matches!(byte, b',' | b' '));
    if !is_like_limits {
        return Some(start + 1);
    }

    let is_known =
        limits[0].is_ascii_digit() && !limits.contains(&b' ') && limits.split(|byte| *byte == b',').count() < 3;

    is_known.then_some(start + length + 1)
}

/// Returns the end of an escape sequence, whose backslash is before `index`.
fn skip_escape(body: &[u8], index: usize) -> Option<usize> {
    let end = index + 1;
    let find = |close: u8| Some(end + 1 + body.get(end + 1..)?.iter().position(|byte| *byte == close)? + 1);
    let count = |is_digit: fn(&u8) -> bool, limit: usize| {
        body[end..].iter().take(limit).take_while(|byte| is_digit(byte)).count()
    };

    match (*body.get(index)?, body.get(end)) {
        (b'Q' | b'E', _) => None,
        (b'x' | b'p' | b'P' | b'g' | b'k' | b'o' | b'N', Some(b'{')) => find(b'}'),
        (b'g' | b'k', Some(b'<')) => find(b'>'),
        (b'g' | b'k', Some(b'\'')) => find(b'\''),
        (b'x', _) => Some(end + count(u8::is_ascii_hexdigit, 2)),
        (b'p' | b'P' | b'c', Some(_)) => Some(end + 1),
        (b'0'..=b'9', _) => Some(end + count(u8::is_ascii_digit, 2)),
        (b'g', _) => None,
        _ => Some(end),
    }
}

/// Returns the end of a character class, whose bracket is before `index`.
fn skip_class(body: &[u8], mut index: usize) -> Option<usize> {
    index += usize::from(body.get(index) == Some(&b'^'));
    index += usize::from(body.get(index) == Some(&b']'));

    loop {
        match (*body.get(index)?, body.get(index + 1)) {
            (b'\\', Some(b'Q' | b'E')) => return None,
            (b'\\', _) => index += 2,
            (b'[', Some(b':')) => {
                index += body[index..].windows(2).position(|pair| pair == b":]").map_or(1, |length| length + 2);
            }
            (b']', _) => return Some(index + 1),
            _ => index += 1,
        }
    }
}

/// Returns what a parenthesis before `index` opens, with the place where its content starts, or where it ends.
///
/// A group with a condition, such as `(?(1)a|b)` or `(?(DEFINE)...)`, starts after the condition. A condition that is a
/// lookaround has no answer.
fn get_opening(body: &[u8], index: usize) -> Option<Opening> {
    match body.get(index) {
        Some(b'*') => return None,
        Some(b'?') => {}
        _ => return Some(Opening::Group(index)),
    }

    let index = index + 1;
    let find = |from: usize, close: u8| Some(from + body[from..].iter().position(|byte| *byte == close)? + 1);

    match (*body.get(index)?, body.get(index + 1)) {
        (b'#', _) => find(index, b')').map(Opening::Comment),
        (b'(', Some(b'?' | b'*')) => None,
        (b'(', _) => find(index + 1, b')').map(Opening::Group),
        (b'R', Some(b')')) => Some(Opening::Element(index + 2)),
        (b'&', _) | (b'P', Some(b'>' | b'=')) | (b'0'..=b'9', _) | (b'+' | b'-', Some(b'0'..=b'9')) => {
            find(index, b')').map(Opening::Element)
        }
        (b':' | b'=' | b'!' | b'>' | b'|', _) => Some(Opening::Group(index + 1)),
        (b'<', Some(b'=' | b'!')) => Some(Opening::Group(index + 2)),
        (b'<', _) | (b'P', Some(b'<')) => find(index, b'>').map(Opening::Group),
        (b'\'', _) => find(index + 1, b'\'').map(Opening::Group),
        _ => {
            let end = index + body[index..].iter().position(|byte| !b"JUimns-".contains(byte))?;

            match body[end] {
                b':' if end > index => Some(Opening::Group(end + 1)),
                b')' if end > index => Some(Opening::Options(end + 1)),
                _ => None,
            }
        }
    }
}
