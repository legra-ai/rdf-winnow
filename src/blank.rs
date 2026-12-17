//! Blank-node label primitive.
//!
//! Grammar: `BLANK_NODE_LABEL ::= '_:' (PN_CHARS_U | [0-9]) ((PN_CHARS | '.')*
//! PN_CHARS)?`. Returns the byte slice of the label **without** the `_:`
//! prefix.

use iri_namespace::NameProduction;
use winnow::Parser;

use crate::scanned::ScannedName;
use crate::{Input, RdfResult};

/// Whether `label` is a whole blank-node label body (the text after
/// `_:`), as a writer checks before emitting it.
#[must_use]
pub fn is_blank_node_label(label: &str) -> bool {
    let scan = NameProduction::PnLocalSparql10.scan(label.as_bytes());
    !label.is_empty() && scan.length() == label.len()
}

/// Match a blank-node label, returning the label bytes (without the
/// leading `_:`). The label body is the SPARQL 1.0 `PN_LOCAL`
/// production, scanned by [`iri_namespace`].
pub fn blank_node_label<'a>(input: &mut Input<'a>) -> RdfResult<&'a [u8]> {
    (b'_', b':').parse_next(input)?;
    NameProduction::PnLocalSparql10
        .take(input, "blank_node_label")
        .map(str::as_bytes)
}

#[cfg(test)]
mod tests {
    use winnow::Partial;
    use winnow::error::ErrMode;
    use winnow::stream::StreamIsPartial;

    use super::*;

    fn input(bytes: &[u8]) -> Input<'_> {
        Partial::new(bytes)
    }

    #[test]
    fn completed_input_leaves_the_final_dot() {
        let mut inp = input(b"_:foo.");
        let _ = inp.complete();
        assert_eq!(blank_node_label(&mut inp).unwrap(), b"foo");
        assert_eq!(&*inp, b".");
    }

    #[test]
    fn matches_simple_label() {
        let mut inp = input(b"_:foo ");
        let s = blank_node_label(&mut inp).unwrap();
        assert_eq!(s, b"foo");
        assert_eq!(&*inp, b" ");
    }

    #[test]
    fn matches_label_starting_with_digit() {
        let mut inp = input(b"_:1abc ");
        let s = blank_node_label(&mut inp).unwrap();
        assert_eq!(s, b"1abc");
    }

    #[test]
    fn matches_label_with_hyphen_and_underscore() {
        let mut inp = input(b"_:foo-bar_baz ");
        let s = blank_node_label(&mut inp).unwrap();
        assert_eq!(s, b"foo-bar_baz");
    }

    #[test]
    fn strips_trailing_dot() {
        let mut inp = input(b"_:foo.bar. ");
        let s = blank_node_label(&mut inp).unwrap();
        assert_eq!(s, b"foo.bar");
        assert_eq!(&*inp, b". ");
    }

    #[test]
    fn mixes_ascii_runs_with_unicode_code_points() {
        let mut inp = input("_:a.é·b..c\u{203F}. ".as_bytes());
        let s = blank_node_label(&mut inp).unwrap();
        assert_eq!(s, "a.é·b..c\u{203F}".as_bytes());
        assert_eq!(&*inp, b". ");
    }

    #[test]
    fn whole_labels() {
        assert!(is_blank_node_label("b0.x-1"));
        assert!(is_blank_node_label("1é"));
        assert!(!is_blank_node_label(""));
        assert!(!is_blank_node_label("a."));
        assert!(!is_blank_node_label("-a"));
        assert!(!is_blank_node_label("a b"));
    }

    #[test]
    fn rejects_empty_label() {
        let mut inp = input(b"_: ");
        assert!(blank_node_label(&mut inp).is_err());
    }

    #[test]
    fn rejects_missing_prefix() {
        let mut inp = input(b"foo ");
        assert!(blank_node_label(&mut inp).is_err());
    }

    #[test]
    fn incomplete_after_prefix_only() {
        let mut inp = input(b"_:");
        let err = blank_node_label(&mut inp).unwrap_err();
        assert!(matches!(err, ErrMode::Incomplete(_)));
    }

    #[test]
    fn incomplete_at_eof_after_run() {
        let mut inp = input(b"_:foo");
        let err = blank_node_label(&mut inp).unwrap_err();
        assert!(matches!(err, ErrMode::Incomplete(_)));
    }
}
