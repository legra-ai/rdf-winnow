//! OWL 2 Functional-Style Syntax punctuation.

use winnow::stream::{Stream, StreamIsPartial};

use super::window::Window;
use crate::scanned::backtrack;
use crate::{Input, RdfResult};

/// A Functional-Style Syntax punctuation token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FunctionalPunctuation {
    /// `(`
    Open,
    /// `)`
    Close,
    /// `=`, in a prefix declaration.
    Equals,
    /// `^^`, between a literal and its datatype.
    DatatypeMarker,
}

impl FunctionalPunctuation {
    /// Whether `byte` ends a Functional-Style name or number token:
    /// whitespace, `#`, a quote, `@`, `<`, `>`, or the first byte of a
    /// punctuation token.
    #[must_use]
    pub const fn is_delimiter(byte: u8) -> bool {
        matches!(
            byte,
            b' ' | b'\t'
                | b'\r'
                | b'\n'
                | b'#'
                | b'"'
                | b'@'
                | b'('
                | b')'
                | b'='
                | b'^'
                | b'<'
                | b'>'
        )
    }

    /// The token as written.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "(",
            Self::Close => ")",
            Self::Equals => "=",
            Self::DatatypeMarker => "^^",
        }
    }
}

/// Match one Functional-Style punctuation token.
#[inline]
pub fn functional_punctuation(input: &mut Input<'_>) -> RdfResult<FunctionalPunctuation> {
    let window = Window::of(input);
    let (token, width) = match window {
        [] => return Window::ended(input, "functional_punctuation"),
        [b'(', ..] => (FunctionalPunctuation::Open, 1),
        [b')', ..] => (FunctionalPunctuation::Close, 1),
        [b'=', ..] => (FunctionalPunctuation::Equals, 1),
        [b'^', b'^', ..] => (FunctionalPunctuation::DatatypeMarker, 2),
        [b'^'] if input.is_partial() => return Window::ended(input, "functional_punctuation"),
        _ => return Err(backtrack(input, "functional_punctuation")),
    };
    input.next_slice(width);
    Ok(token)
}
