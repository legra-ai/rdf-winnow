//! Manchester Syntax numeric literals.

use winnow::error::{ErrMode, Needed};
use winnow::stream::{Stream, StreamIsPartial};

use super::window::Window;
use crate::scanned::backtrack;
use crate::{Input, RdfResult};

/// Which Manchester numeric literal a number is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwlNumberKind {
    /// `integerLiteral`, an `xsd:integer`.
    Integer,
    /// `decimalLiteral`, an `xsd:decimal`.
    Decimal,
    /// `floatingPointLiteral`, an `xsd:float`.
    Float,
}

/// A Manchester numeric literal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwlNumber<'a> {
    text: &'a str,
    kind: OwlNumberKind,
}

impl<'a> OwlNumber<'a> {
    /// The whole token, with any sign and the `f`/`F` suffix of a float.
    #[must_use]
    pub fn text(&self) -> &'a str {
        self.text
    }

    /// The lexical form of the literal: the token without the `f`/`F`
    /// suffix of a float.
    #[must_use]
    pub fn lexical(&self) -> &'a str {
        match self.kind {
            OwlNumberKind::Float => &self.text[..self.text.len() - 1],
            _ => self.text,
        }
    }

    /// Which literal this is.
    #[must_use]
    pub fn kind(&self) -> OwlNumberKind {
        self.kind
    }
}

/// The parts of a numeric token, measured on a byte window. `open` records
/// whether any lookahead reached the end of the window, where more input
/// could change the verdict.
struct Shape<'w> {
    window: &'w [u8],
    at: usize,
    open: bool,
}

impl Shape<'_> {
    fn peek(&mut self, at: usize) -> Option<u8> {
        let byte = self.window.get(at).copied();
        self.open |= byte.is_none();
        byte
    }

    fn digits_at(&mut self, at: usize) -> usize {
        let mut end = at;
        while self.peek(end).is_some_and(|byte| byte.is_ascii_digit()) {
            end += 1;
        }
        end - at
    }

    fn skip_sign(&mut self) {
        if matches!(self.peek(self.at), Some(b'+' | b'-')) {
            self.at += 1;
        }
    }

    /// `'.' digits`, taken only when at least one digit follows.
    fn fraction(&mut self) -> bool {
        if self.peek(self.at) != Some(b'.') {
            return false;
        }
        let digits = self.digits_at(self.at + 1);
        if digits == 0 {
            return false;
        }
        self.at += 1 + digits;
        true
    }

    /// `exponent` then `f`/`F`, taken together or not at all: an exponent
    /// only occurs in a float.
    fn float_tail(&mut self) -> bool {
        let mut at = self.at;
        if matches!(self.peek(at), Some(b'e' | b'E')) {
            at += 1;
            if matches!(self.peek(at), Some(b'+' | b'-')) {
                at += 1;
            }
            let digits = self.digits_at(at);
            if digits == 0 {
                return false;
            }
            at += digits;
        }
        if !matches!(self.peek(at), Some(b'f' | b'F')) {
            return false;
        }
        self.at = at + 1;
        true
    }

    fn kind(&mut self) -> Option<OwlNumberKind> {
        self.skip_sign();
        let whole = self.digits_at(self.at);
        self.at += whole;
        let fraction = self.fraction();
        if whole == 0 && !fraction {
            return None;
        }
        Some(if self.float_tail() {
            OwlNumberKind::Float
        } else if fraction {
            OwlNumberKind::Decimal
        } else {
            OwlNumberKind::Integer
        })
    }
}

/// Match the longest Manchester `integerLiteral`, `decimalLiteral` or
/// `floatingPointLiteral` at the start of the input.
///
/// The caller checks that a delimiter follows: `1st` yields the integer `1`
/// followed by `st`, which is not a number but a `simpleIRI`.
pub fn manchester_number<'a>(input: &mut Input<'a>) -> RdfResult<OwlNumber<'a>> {
    let mut shape = Shape {
        window: Window::of(input),
        at: 0,
        open: false,
    };
    let kind = shape.kind();
    if shape.open && input.is_partial() {
        return Err(ErrMode::Incomplete(Needed::Unknown));
    }
    let Some(kind) = kind else {
        return Err(backtrack(input, "manchester_number"));
    };
    let text = input.next_slice(shape.at);
    let text = core::str::from_utf8(text).expect("numeric tokens are ASCII");
    Ok(OwlNumber { text, kind })
}
