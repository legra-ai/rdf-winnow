//! `quotedString ::= '"' ( [^"\\] | '\"' | '\\' )* '"'`.

use std::borrow::Cow;

use winnow::stream::Stream;

use super::window::Window;
use crate::scanned::backtrack;
use crate::{Input, RdfResult};

/// An OWL 2 `quotedString`: the text between the quotes, as written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuotedString<'a> {
    raw: &'a str,
    escaped: bool,
}

impl<'a> QuotedString<'a> {
    /// The text between the quotes with its escapes still in place.
    #[must_use]
    pub fn raw(&self) -> &'a str {
        self.raw
    }

    /// Whether the text contains `\"` or `\\`.
    #[must_use]
    pub fn has_escapes(&self) -> bool {
        self.escaped
    }

    /// The string value: the raw text with `\"` and `\\` replaced by the
    /// escaped character. Borrows when there is nothing to replace.
    #[must_use]
    pub fn value(&self) -> Cow<'a, str> {
        if !self.escaped {
            return Cow::Borrowed(self.raw);
        }
        let mut value = String::with_capacity(self.raw.len());
        let mut rest = self.raw;
        while let Some(at) = rest.find('\\') {
            value.push_str(&rest[..at]);
            value.push_str(&rest[at + 1..at + 2]);
            rest = &rest[at + 2..];
        }
        value.push_str(rest);
        Cow::Owned(value)
    }
}

/// Match an OWL 2 `quotedString`. Only `\"` and `\\` are escapes; any other
/// backslash is a syntax error, found in the same pass that finds the
/// closing quote. The text must be UTF-8 (else the label is
/// `quoted_string_utf8`).
#[inline]
pub fn quoted_string<'a>(input: &mut Input<'a>) -> RdfResult<QuotedString<'a>> {
    let window = Window::of(input);
    let Some((&b'"', body)) = window.split_first() else {
        return match window.first() {
            None => Window::ended(input, "quoted_string"),
            Some(_) => Err(backtrack(input, "quoted_string")),
        };
    };
    let mut at = 0;
    let mut escaped = false;
    let close = loop {
        let Some(found) = memchr::memchr2(b'"', b'\\', &body[at..]) else {
            return Window::ended(input, "quoted_string");
        };
        at += found;
        if body[at] == b'"' {
            break at;
        }
        match body.get(at + 1) {
            None => return Window::ended(input, "quoted_string"),
            Some(b'"' | b'\\') => {
                escaped = true;
                at += 2;
            }
            Some(_) => return Err(backtrack(input, "quoted_string_escape")),
        }
    };
    let raw =
        core::str::from_utf8(&body[..close]).map_err(|_| backtrack(input, "quoted_string_utf8"))?;
    input.next_slice(close + 2);
    Ok(QuotedString { raw, escaped })
}
