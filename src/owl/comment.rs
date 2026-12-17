//! `#` comments of the OWL 2 syntaxes.

use winnow::stream::Stream;

use super::window::Window;
use crate::scanned::backtrack;
use crate::{Input, RdfResult};

/// Match a `#` comment up to, not including, the line break, and return
/// its text after the `#`, which must be UTF-8 (else the label is
/// `owl_comment_utf8`). On partial input the
/// comment is `Incomplete` until a line break is seen; at the end of
/// complete input the comment ends there.
#[inline]
pub fn owl_comment<'a>(input: &mut Input<'a>) -> RdfResult<&'a str> {
    let window = Window::of(input);
    let Some((&b'#', body)) = window.split_first() else {
        return match window.first() {
            None => Window::ended(input, "owl_comment"),
            Some(_) => Err(backtrack(input, "owl_comment")),
        };
    };
    let end = if let Some(end) = memchr::memchr2(b'\n', b'\r', body) {
        end
    } else {
        Window::open_run(input, window.len())?;
        body.len()
    };
    let text =
        core::str::from_utf8(&body[..end]).map_err(|_| backtrack(input, "owl_comment_utf8"))?;
    input.next_slice(end + 1);
    Ok(text)
}
