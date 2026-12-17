//! Name tokens taken through [`iri_namespace::NameProduction::scan`], so
//! the character rules of `PN_PREFIX`, `PN_LOCAL` and blank-node labels
//! live in `iri-namespace` alone and are checked in the scanning pass.

use iri_namespace::NameProduction;
use winnow::error::{AddContext, ContextError, ErrMode, Needed, ParserError, StrContext};
use winnow::stream::{Stream, StreamIsPartial};

use crate::{Input, RdfResult};

/// A name production read from partial input.
pub(crate) trait ScannedName {
    /// Consume the longest name at the start of `input`, as text: the
    /// scan reads whole UTF-8 scalars, so it is not checked again.
    ///
    /// Returns `Incomplete` when the buffer ends inside the name on partial
    /// input, and a `Backtrack` labelled `label` when no name starts here.
    fn take<'a>(self, input: &mut Input<'a>, label: &'static str) -> RdfResult<&'a str>;

    /// Like [`Self::take`], but an empty name is a match.
    fn take_optional<'a>(self, input: &mut Input<'a>) -> RdfResult<&'a str>;
}

impl ScannedName for NameProduction {
    #[inline]
    fn take<'a>(self, input: &mut Input<'a>, label: &'static str) -> RdfResult<&'a str> {
        let name = self.take_optional(input)?;
        if name.is_empty() {
            return Err(backtrack(input, label));
        }
        Ok(name)
    }

    #[inline]
    fn take_optional<'a>(self, input: &mut Input<'a>) -> RdfResult<&'a str> {
        let window: &'a [u8] = input;
        let (scan, name) = self.scan_text(window);
        if scan.is_open() && input.is_partial() {
            return Err(ErrMode::Incomplete(Needed::Unknown));
        }
        input.next_slice(scan.length());
        Ok(name)
    }
}

/// A labelled `Backtrack` error at the current position.
pub(crate) fn backtrack(input: &Input<'_>, label: &'static str) -> ErrMode<ContextError> {
    let checkpoint = input.checkpoint();
    let error = <ContextError as ParserError<Input<'_>>>::from_input(input);
    ErrMode::Backtrack(error.add_context(input, &checkpoint, StrContext::Label(label)))
}
