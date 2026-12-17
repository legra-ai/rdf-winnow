//! Character-class predicates for the W3C Turtle 1.2 `PN_CHARS_BASE`,
//! `PN_CHARS_U`, and `PN_CHARS` productions, answered by
//! [`iri_namespace::CharClass`].

use iri_namespace::CharClass;

/// `true` if `c` is in `PN_CHARS_BASE`.
#[must_use]
#[inline]
pub fn is_pn_chars_base(c: char) -> bool {
    CharClass::is_base(c)
}

/// `true` if `c` is in `PN_CHARS_U`.
#[must_use]
#[inline]
pub fn is_pn_chars_u(c: char) -> bool {
    CharClass::is_base_or_underscore(c)
}

/// `true` if `c` is in `PN_CHARS`.
#[must_use]
#[inline]
pub fn is_pn_chars(c: char) -> bool {
    CharClass::is_name_char(c)
}
