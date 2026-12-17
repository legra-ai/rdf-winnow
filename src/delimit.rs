//! Delimiting tokens of complete input without validating their bodies.
//!
//! The primitives in the other modules validate a token while they
//! consume it, and work on partial input. When the input is complete and
//! the caller validates each body anyway — an IRI with an RFC 3987
//! parser, a string while it decodes its escapes — scanning the body a
//! second time is waste. These functions only find where a token ends,
//! with a vectorised search for its closing delimiter.
//!
//! Every byte that an `IRIREF` or a short string may not contain
//! unescaped is also rejected by the validation the caller still owes:
//! RFC 3987 admits none of the bytes `IRIREF` forbids, and an escape
//! decoder rejects a malformed escape.

use core::ops::Range;

/// Where a token found at the start of a byte slice ends, and where its
/// body lies within it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Delimited {
    consumed: usize,
    body: Range<usize>,
}

impl Delimited {
    /// Bytes the token takes, delimiters included.
    #[must_use]
    pub fn consumed(&self) -> usize {
        self.consumed
    }

    /// The body's position: the bytes between the delimiters, escapes
    /// still encoded.
    #[must_use]
    pub fn body(&self) -> Range<usize> {
        self.body.clone()
    }

    /// An `IRIREF`: `<`, then everything up to the first `>`. The body
    /// must still be validated as an IRI after decoding its escapes.
    #[must_use]
    pub fn iri_ref(bytes: &[u8]) -> Option<Self> {
        if bytes.first() != Some(&b'<') {
            return None;
        }
        let end = 1 + memchr::memchr(b'>', &bytes[1..])?;
        Some(Self {
            consumed: end + 1,
            body: 1..end,
        })
    }

    /// A short string, `"..."` or `'...'`: the opening `quote`, then
    /// everything up to the next `quote` that no backslash escapes.
    /// Returns `None` at a line feed or carriage return, which a short
    /// string cannot contain. Escapes must still be decoded and checked.
    #[must_use]
    pub fn short_string(bytes: &[u8], quote: u8) -> Option<Self> {
        if bytes.first() != Some(&quote) {
            return None;
        }
        let mut at = 1;
        loop {
            at += memchr::memchr2(quote, b'\\', bytes.get(at..)?)?;
            if bytes[at] == quote {
                break;
            }
            at += 2;
        }
        memchr::memchr2(b'\n', b'\r', &bytes[1..at])
            .is_none()
            .then_some(Self {
                consumed: at + 1,
                body: 1..at,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::Delimited;

    #[test]
    fn delimits_an_iri_without_reading_its_body() {
        let token = Delimited::iri_ref(b"<http://example.org/a b> .").unwrap();
        assert_eq!(token.consumed(), 24);
        assert_eq!(token.body(), 1..23);
        assert_eq!(Delimited::iri_ref(b"<>x").unwrap().body(), 1..1);
        assert_eq!(Delimited::iri_ref(b"<unterminated"), None);
        assert_eq!(Delimited::iri_ref(b"x<a>"), None);
    }

    #[test]
    fn delimits_a_short_string_past_escaped_quotes() {
        let token = Delimited::short_string(br#""a\"b\\" ."#, b'"').unwrap();
        assert_eq!(token.consumed(), 8);
        assert_eq!(token.body(), 1..7);
        let single = Delimited::short_string(br"'it\'s' .", b'\'').unwrap();
        assert_eq!(single.body(), 1..6);
        assert_eq!(Delimited::short_string(br#""a" "#, b'\''), None);
    }

    #[test]
    fn refuses_unterminated_and_multi_line_short_strings() {
        assert_eq!(Delimited::short_string(br#""abc"#, b'"'), None);
        assert_eq!(Delimited::short_string(br#""ab\"#, b'"'), None);
        assert_eq!(Delimited::short_string(b"\"a\nb\"", b'"'), None);
        assert_eq!(Delimited::short_string(b"\"a\rb\"", b'"'), None);
    }
}
