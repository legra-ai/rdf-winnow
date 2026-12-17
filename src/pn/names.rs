//! The `PN_PREFIX` and `PN_LOCAL` productions.

use iri_namespace::NameProduction;

use crate::scanned::ScannedName;
use crate::{Input, RdfResult};

/// Match a `PN_PREFIX` and return the recognized byte slice.
///
/// Grammar: `PN_CHARS_BASE ((PN_CHARS | '.')* PN_CHARS)?`. Trailing
/// `.` code points are excluded from the returned slice.
pub fn pn_prefix<'a>(input: &mut Input<'a>) -> RdfResult<&'a [u8]> {
    NameProduction::PnPrefix
        .take(input, "pn_prefix")
        .map(str::as_bytes)
}

/// Match a `PN_LOCAL` and return the recognized byte slice (PLX
/// escapes are included verbatim).
pub fn pn_local<'a>(input: &mut Input<'a>) -> RdfResult<&'a [u8]> {
    NameProduction::PnLocal
        .take(input, "pn_local")
        .map(str::as_bytes)
}
