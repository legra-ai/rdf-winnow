//! Manchester Syntax punctuation.

use winnow::stream::{Stream, StreamIsPartial};

use super::window::Window;
use crate::scanned::backtrack;
use crate::{Input, RdfResult};

/// A Manchester Syntax punctuation token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManchesterPunctuation {
    /// `,`
    Comma,
    /// `(`
    OpenParen,
    /// `)`
    CloseParen,
    /// `{`
    OpenBrace,
    /// `}`
    CloseBrace,
    /// `[`
    OpenBracket,
    /// `]`
    CloseBracket,
    /// `^^`, between a literal and its datatype.
    DatatypeMarker,
    /// `<=`, a facet.
    LessEqual,
    /// `<`, a facet.
    Less,
    /// `>=`, a facet.
    GreaterEqual,
    /// `>`, a facet.
    Greater,
}

impl ManchesterPunctuation {
    /// Whether `byte` ends a Manchester name or number token: whitespace,
    /// `#`, a quote, `@`, or the first byte of a punctuation token.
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
                | b','
                | b'('
                | b')'
                | b'{'
                | b'}'
                | b'['
                | b']'
                | b'^'
                | b'<'
                | b'>'
        )
    }

    /// The token as written.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Comma => ",",
            Self::OpenParen => "(",
            Self::CloseParen => ")",
            Self::OpenBrace => "{",
            Self::CloseBrace => "}",
            Self::OpenBracket => "[",
            Self::CloseBracket => "]",
            Self::DatatypeMarker => "^^",
            Self::LessEqual => "<=",
            Self::Less => "<",
            Self::GreaterEqual => ">=",
            Self::Greater => ">",
        }
    }

    fn single(byte: u8) -> Option<Self> {
        Some(match byte {
            b',' => Self::Comma,
            b'(' => Self::OpenParen,
            b')' => Self::CloseParen,
            b'{' => Self::OpenBrace,
            b'}' => Self::CloseBrace,
            b'[' => Self::OpenBracket,
            b']' => Self::CloseBracket,
            _ => return None,
        })
    }
}

/// Match one Manchester punctuation token. `<` here is the facet; a full
/// IRI is matched with [`super::full_iri`] where the grammar expects one.
#[inline]
pub fn manchester_punctuation(input: &mut Input<'_>) -> RdfResult<ManchesterPunctuation> {
    let window = Window::of(input);
    let Some(&first) = window.first() else {
        return Window::ended(input, "manchester_punctuation");
    };
    if let Some(token) = ManchesterPunctuation::single(first) {
        input.next_slice(1);
        return Ok(token);
    }
    if !matches!(first, b'^' | b'<' | b'>') {
        return Err(backtrack(input, "manchester_punctuation"));
    }
    let Some(&second) = window.get(1) else {
        // `^` needs its pair, and `<` or `>` may be followed by `=` in the
        // next chunk; at the end of complete input `<` and `>` stand alone.
        if first == b'^' || input.is_partial() {
            return Window::ended(input, "manchester_punctuation");
        }
        input.next_slice(1);
        return Ok(if first == b'<' {
            ManchesterPunctuation::Less
        } else {
            ManchesterPunctuation::Greater
        });
    };
    let (token, width) = match (first, second) {
        (b'^', b'^') => (ManchesterPunctuation::DatatypeMarker, 2),
        (b'<', b'=') => (ManchesterPunctuation::LessEqual, 2),
        (b'>', b'=') => (ManchesterPunctuation::GreaterEqual, 2),
        (b'<', _) => (ManchesterPunctuation::Less, 1),
        (b'>', _) => (ManchesterPunctuation::Greater, 1),
        _ => return Err(backtrack(input, "manchester_punctuation")),
    };
    input.next_slice(width);
    Ok(token)
}
