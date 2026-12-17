//! OWL names: `abbreviatedIRI`, `prefixName` and Manchester `simpleIRI`,
//! scanned by [`iri_namespace::NameProduction`].

use iri_namespace::NameProduction;
use winnow::stream::Stream;

use super::window::Window;
use crate::scanned::{ScannedName, backtrack};
use crate::{Input, RdfResult};

/// `prefix:local`: a SPARQL `PNAME_LN`, or a `PNAME_NS` when the local name
/// is empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrefixedName<'a> {
    prefix: &'a str,
    local: &'a str,
}

impl<'a> PrefixedName<'a> {
    /// The `PN_PREFIX`, empty for the default prefix.
    #[must_use]
    pub fn prefix(&self) -> &'a str {
        self.prefix
    }

    /// The local name as written. From [`owl_name`] it is a SPARQL 1.0
    /// `PN_LOCAL`, which has no escapes, so it is also the IRI suffix; from
    /// [`sparql_prefixed_name`] it may hold `PLX` escapes.
    #[must_use]
    pub fn local(&self) -> &'a str {
        self.local
    }

    /// Whether this is a `PNAME_NS` (`prefix:` with no local name).
    #[must_use]
    pub fn is_namespace(&self) -> bool {
        self.local.is_empty()
    }
}

/// An OWL name token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwlName<'a> {
    /// `prefix:local` or `prefix:`. Manchester frame keywords such as
    /// `SubClassOf:` have this shape with an empty local name.
    Prefixed(PrefixedName<'a>),
    /// A name without a colon: a keyword, or a Manchester `simpleIRI`
    /// (a SPARQL 1.0 `PN_LOCAL`).
    Bare(&'a str),
}

/// Match an OWL name: a `PN_PREFIX`-or-empty prefix, `:` and an optional
/// SPARQL 1.0 `PN_LOCAL`; or a bare SPARQL 1.0 `PN_LOCAL`.
///
/// The caller checks that a delimiter of its syntax follows.
pub fn owl_name<'a>(input: &mut Input<'a>) -> RdfResult<OwlName<'a>> {
    prefixed(input, NameProduction::PnLocalSparql10)
}

/// Match a SPARQL 1.1 / Turtle `PNAME_LN` or `PNAME_NS` (local names with
/// `PLX` escapes). A name without a colon is returned as
/// [`OwlName::Bare`] only when it is a `PN_PREFIX`.
pub fn sparql_prefixed_name<'a>(input: &mut Input<'a>) -> RdfResult<OwlName<'a>> {
    prefixed(input, NameProduction::PnLocal)
}

fn prefixed<'a>(input: &mut Input<'a>, local: NameProduction) -> RdfResult<OwlName<'a>> {
    let prefix = NameProduction::PnPrefix.take_optional(input)?;
    match Window::of(input).first() {
        Some(b':') => {
            input.next_slice(1);
            let local = local.take_optional(input)?;
            Ok(OwlName::Prefixed(PrefixedName {
                prefix: scanned_text(prefix),
                local: scanned_text(local),
            }))
        }
        _ if !prefix.is_empty() => Ok(OwlName::Bare(scanned_text(prefix))),
        _ if local == NameProduction::PnLocalSparql10 => {
            let bare = local.take(input, "owl_name")?;
            Ok(OwlName::Bare(scanned_text(bare)))
        }
        _ => Err(backtrack(input, "sparql_prefixed_name")),
    }
}

/// The text of scanned name bytes, which are whole UTF-8 scalars.
fn scanned_text(bytes: &[u8]) -> &str {
    core::str::from_utf8(bytes).expect("a name scan ends on a scalar boundary")
}
