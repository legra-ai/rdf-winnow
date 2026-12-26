//! A byte order mark is skipped once, at the start of a document only.

use rdf_winnow::ByteOrderMark;

const MARK: &[u8] = b"\xEF\xBB\xBF";

/// What a reader skips that gets `document` in pieces of `size` bytes, with
/// the bytes it held when it knew.
fn skipped(document: &[u8], size: usize) -> (usize, usize) {
    let mut held = 0;
    loop {
        if let Some(length) = ByteOrderMark::skip(&document[..held], false) {
            return (length, held);
        }
        if held == document.len() {
            let length = ByteOrderMark::skip(document, true).expect("an answer at the end");
            return (length, held);
        }
        held = document.len().min(held.saturating_add(size));
    }
}

#[test]
fn one_mark_is_skipped_however_the_reads_divide_it() {
    for rest in [&b""[..], b"<", b"<a:b> <a:c> 1 .\n", MARK, b"\xEF"] {
        let document = [MARK, rest].concat();
        for size in [1, 2, 3, 4, usize::MAX] {
            assert_eq!(skipped(&document, size).0, 3, "{document:?} by {size}");
        }
    }
}

#[test]
fn anything_else_is_left_to_the_parser() {
    for document in [
        &b""[..],
        b"x",
        b" \xEF\xBB\xBF",
        b"\xBB\xBF",
        b"\xEF",
        b"\xEF\xBB",
        b"\xEF\xBBx",
        b"\xEFx",
        // U+FF21, which a prefix may start with.
        b"\xEF\xBC\xA1:",
        // UTF-16.
        b"\xFE\xFF",
        b"\xFF\xFE",
    ] {
        for size in [1, 2, 3, 4, usize::MAX] {
            assert_eq!(skipped(document, size).0, 0, "{document:?} by {size}");
        }
    }
}

#[test]
fn no_more_is_asked_for_than_the_answer_needs() {
    assert_eq!(skipped(b"<a:b>", 1), (0, 1));
    assert_eq!(skipped(b"\xEF\xBC\xA1:", 1), (0, 2));
    assert_eq!(skipped(b"\xEF\xBB\xBF<a:b>", 1), (3, 3));
}
