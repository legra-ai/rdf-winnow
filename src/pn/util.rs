//! Shared parsing helpers used by the PN character and name parsers:
//! single-code-point matching.

use winnow::error::ErrMode;
use winnow::stream::Stream;

use crate::scanned::backtrack;
use crate::utf8::utf8_char;
use crate::{Input, RdfResult};

/// Match one code point satisfying `predicate` or back-track.
pub(super) fn char_matching<F>(
    input: &mut Input<'_>,
    predicate: F,
    label: &'static str,
) -> RdfResult<char>
where
    F: Fn(char) -> bool,
{
    let start = input.checkpoint();
    match utf8_char(input) {
        Ok(c) if predicate(c) => Ok(c),
        Ok(_) => {
            input.reset(&start);
            Err(backtrack(input, label))
        }
        Err(ErrMode::Incomplete(needed)) => {
            input.reset(&start);
            Err(ErrMode::Incomplete(needed))
        }
        Err(e) => {
            input.reset(&start);
            Err(e)
        }
    }
}
