//! Access to the unread bytes of a partial input with their full lifetime.

use winnow::error::{ErrMode, Needed};
use winnow::stream::{Stream, StreamIsPartial};

use crate::scanned::backtrack;
use crate::{Input, RdfResult};

/// The unread bytes of an [`Input`].
pub(super) struct Window;

impl Window {
    /// Every unread byte, borrowed for the input's lifetime.
    #[inline]
    pub(super) fn of<'a>(input: &Input<'a>) -> &'a [u8] {
        input.peek_slice(input.eof_offset())
    }

    /// `Incomplete` when a run of `length` bytes reaches the end of partial
    /// input, so more bytes could extend it.
    #[inline]
    pub(super) fn open_run(input: &Input<'_>, length: usize) -> RdfResult<()> {
        if length == input.eof_offset() && input.is_partial() {
            return Err(ErrMode::Incomplete(Needed::Unknown));
        }
        Ok(())
    }

    /// `Incomplete` on partial input, else a `Backtrack` labelled `label`:
    /// the verdict when the bytes end inside a token.
    #[inline]
    pub(super) fn ended<T>(input: &Input<'_>, label: &'static str) -> RdfResult<T> {
        if input.is_partial() {
            Err(ErrMode::Incomplete(Needed::Unknown))
        } else {
            Err(backtrack(input, label))
        }
    }
}
