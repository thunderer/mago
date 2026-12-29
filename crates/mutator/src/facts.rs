//! What a project knows about a file beyond its text: types, signatures, and class hierarchies.
//!
//! The mutators ask for these facts through [`Facts`], so that this crate does not depend on an analyzer. A provider
//! answers only what it knows for certain. Without an answer, a mutator makes only the mutants that the text allows.

use std::fmt::Debug;

use mago_span::Span;
use mago_word::Word;

/// Answers questions about the project that contains a file.
///
/// Every answer can be missing. The default is that nothing is known.
pub trait Facts: Debug + Sync {
    /// Returns the values that the expression at a place can have.
    fn get_type(&self, _expression: Span) -> Option<Type> {
        None
    }

    /// Determines whether the type of the expression at a place comes from a docblock, which PHP does not check.
    fn is_type_from_docblock(&self, _expression: Span) -> bool {
        false
    }

    /// Returns the parameters of a function.
    fn get_parameters(&self, _callee: &Callee<'_>) -> Option<Vec<Parameter>> {
        None
    }

    /// Determines whether a class has a child class.
    fn has_child_class(&self, _class: &[u8]) -> Option<bool> {
        None
    }

    /// Determines whether a class extends or implements another one.
    fn is_subclass(&self, _class: &[u8], _ancestor: &[u8]) -> bool {
        false
    }

    /// Determines whether PHP only adds declarations when it loads a class-like: the file of the class-like, and the
    /// files of its ancestors, run no other code.
    fn loads_only_declarations(&self, _class: &[u8]) -> bool {
        false
    }

    /// Determines whether PHP or one of its extensions declares a function.
    fn is_built_in(&self, _callee: &Callee<'_>) -> bool {
        false
    }

    /// Determines whether a function only computes its result, and changes nothing else, also not an argument that it
    /// takes by reference.
    fn is_pure(&self, _callee: &Callee<'_>) -> bool {
        false
    }
}

/// A provider that knows nothing.
#[derive(Debug, Clone, Copy)]
pub struct NoFacts;

impl Facts for NoFacts {}

/// The function that a call names, by its resolved name, and the global function that runs if there is no such function.
#[derive(Debug, Clone, Copy)]
pub struct Callee<'call> {
    pub name: &'call [u8],
    pub fallback: &'call [u8],
}

/// A parameter of a function.
#[derive(Debug, Clone, PartialEq)]
pub struct Parameter {
    /// The name, without the `$`.
    pub name: Vec<u8>,
    pub is_variadic: bool,
    pub is_by_reference: bool,
    /// The declared type, if it is known.
    pub r#type: Option<Type>,
}

/// The values that an expression can have, or that a declaration allows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Type(Vec<Kind>);

/// A group of values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Null,
    True,
    False,
    /// The integers from the first one to the last one.
    Integer(i64, i64),
    /// One number, or any of them.
    Float(Option<f64>),
    /// One string.
    Text(Word),
    /// The strings with some properties.
    String {
        can_be_empty: bool,
        can_be_zero: bool,
        is_numeric: bool,
    },
    Array {
        can_be_empty: bool,
        can_be_filled: bool,
    },
    /// The objects, or the ones of a class.
    Object(Option<Word>),
    /// The cases of an enum, or one of them.
    Case(Word, Option<Word>),
    /// Values that are none of the other ones, such as resources.
    Other,
}

impl Type {
    #[must_use]
    pub const fn new(kinds: Vec<Kind>) -> Self {
        Self(kinds)
    }

    #[must_use]
    pub fn kinds(&self) -> &[Kind] {
        &self.0
    }

    /// Returns the only value of the type, if it has only one.
    #[must_use]
    pub fn get_value(&self) -> Option<Kind> {
        match self.0.as_slice() {
            [kind] if kind.is_value() => Some(*kind),
            _ => None,
        }
    }

    /// Determines whether a value belongs to the type.
    #[must_use]
    pub fn accepts(&self, value: Kind) -> bool {
        self.0.iter().any(|kind| kind.contains(value))
    }

    /// Determines whether each value of the type has a kind that the other type also has, such as an integer, or an
    /// object of one class.
    pub(crate) fn is_kind_of(&self, other: &Self) -> bool {
        !self.0.is_empty() && self.0.iter().all(|kind| other.0.iter().any(|other| kind.is_like(other)))
    }
}

impl Kind {
    pub const EMPTY_ARRAY: Self = Self::Array { can_be_empty: true, can_be_filled: false };
    pub const ANY_ARRAY: Self = Self::Array { can_be_empty: true, can_be_filled: true };
    pub const ANY_STRING: Self = Self::String { can_be_empty: true, can_be_zero: true, is_numeric: false };
    pub const ANY_INTEGER: Self = Self::Integer(i64::MIN, i64::MAX);

    #[must_use]
    pub fn text(text: &[u8]) -> Self {
        Self::Text(Word::new(text))
    }

    /// Determines whether this is one value, and not a group of them.
    const fn is_value(&self) -> bool {
        match self {
            Self::Null | Self::True | Self::False | Self::Float(Some(_)) | Self::Text(_) | Self::Case(_, Some(_)) => {
                true
            }
            Self::Integer(from, to) => *from == *to,
            Self::Array { can_be_filled, .. } => !*can_be_filled,
            Self::Float(None) | Self::String { .. } | Self::Object(_) | Self::Case(_, None) | Self::Other => false,
        }
    }

    fn contains(&self, value: Self) -> bool {
        match (*self, value) {
            (Self::Integer(from, to), Self::Integer(first, last)) => from <= first && last <= to,
            (Self::Float(None), Self::Float(_)) => true,
            (Self::String { can_be_empty, can_be_zero, is_numeric }, Self::Text(text)) => match text.as_bytes() {
                b"" => can_be_empty,
                b"0" => can_be_zero,
                text => !is_numeric || get_number(text).is_some(),
            },
            (Self::Array { can_be_empty, .. }, Self::Array { can_be_filled: false, .. }) => can_be_empty,
            (Self::Case(r#enum, None), Self::Case(other, _)) => r#enum == other,
            (kind, value) => kind == value,
        }
    }

    /// Determines whether a value that is not an integer is equal to an integer for `==`.
    pub(crate) fn is_loosely_equal_to(&self, integer: i64) -> bool {
        match *self {
            Self::True => integer != 0,
            Self::Null | Self::False => integer == 0,
            Self::Float(Some(value)) => value == integer as f64,
            Self::Text(text) => get_number(text.as_bytes()) == Some(integer as f64),
            _ => false,
        }
    }

    pub(crate) fn is_like(&self, other: &Self) -> bool {
        match (*self, *other) {
            (Self::True | Self::False, Self::True | Self::False)
            | (Self::Integer(..), Self::Integer(..))
            | (Self::Float(_), Self::Float(_))
            | (Self::Text(_) | Self::String { .. }, Self::Text(_) | Self::String { .. })
            | (Self::Array { .. }, Self::Array { .. }) => true,
            (Self::Case(r#enum, _), Self::Case(other, _)) => r#enum == other,
            (kind, other) => kind == other,
        }
    }
}

/// Returns the number that PHP compares a string as, or `None` if the string is not numeric.
fn get_number(text: &[u8]) -> Option<f64> {
    let number = std::str::from_utf8(text).ok()?.trim_matches([' ', '\t', '\n', '\r', '\u{b}', '\u{c}']);

    number
        .bytes()
        .all(|byte| matches!(byte, b'0'..=b'9' | b'.' | b'+' | b'-' | b'e' | b'E'))
        .then(|| number.parse().ok())?
}
