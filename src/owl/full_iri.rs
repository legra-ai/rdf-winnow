//! `fullIRI ::= '<' IRI '>'`.

use iri_rfc3987::Iri;
use winnow::stream::Stream;

use super::window::Window;
use crate::scanned::backtrack;
use crate::{Input, RdfResult};

/// Match an OWL 2 `fullIRI` and return its absolute RFC 3987 IRI, borrowed
/// from the input and validated by [`Iri::parse`].
///
/// Unlike [`crate::iri_ref`], the body has no escapes: the bytes between the
/// brackets are the IRI. Bytes that are not UTF-8 fail with the label
/// `full_iri_utf8`.
#[inline]
pub fn full_iri<'a>(input: &mut Input<'a>) -> RdfResult<Iri<&'a str>> {
    let window = Window::of(input);
    let Some((&b'<', rest)) = window.split_first() else {
        return match window.first() {
            None => Window::ended(input, "full_iri"),
            Some(_) => Err(backtrack(input, "full_iri")),
        };
    };
    let Some(close) = memchr::memchr(b'>', rest) else {
        return Window::ended(input, "full_iri");
    };
    let text =
        core::str::from_utf8(&rest[..close]).map_err(|_| backtrack(input, "full_iri_utf8"))?;
    let iri = Iri::parse(text).map_err(|_| backtrack(input, "full_iri"))?;
    input.next_slice(close + 2);
    Ok(iri)
}
