//! The byte order mark that some editors write at the start of a file.
//!
//! U+FEFF at the very start of a UTF-8 document says how its bytes are
//! encoded and is no character of the document. A reader skips one there. A
//! second one, or one anywhere else, is a character like any other: the
//! grammar decides. `PN_CHARS_BASE` includes U+FEFF, so a name may hold it,
//! and it is refused where only white space may stand. A writer never starts
//! a document with one.

/// The UTF-8 byte order mark, U+FEFF.
#[derive(Clone, Copy, Debug)]
pub struct ByteOrderMark;

impl ByteOrderMark {
    const BYTES: &[u8] = "\u{FEFF}".as_bytes();

    /// How many bytes to skip at the start of a document that begins with
    /// `start`: those of a mark, or none.
    ///
    /// `None` when `start` ends inside what may be a mark and is not
    /// `complete`: keep these bytes, read more and ask again. That holds for
    /// at most two bytes. With `complete`, the source has no more bytes and
    /// the answer is never `None`.
    ///
    /// Ask only at the start of a document, and once. The skipped bytes still
    /// count in byte offsets, which are those in the source.
    ///
    /// ```
    /// use rdf_winnow::ByteOrderMark;
    ///
    /// assert_eq!(ByteOrderMark::skip(b"\xEF\xBB", false), None);
    /// assert_eq!(ByteOrderMark::skip(b"\xEF\xBB\xBF<a:b>", false), Some(3));
    /// assert_eq!(ByteOrderMark::skip(b"<a:b>", false), Some(0));
    /// ```
    #[must_use]
    pub fn skip(start: &[u8], complete: bool) -> Option<usize> {
        if start.starts_with(Self::BYTES) {
            Some(Self::BYTES.len())
        } else if !complete && Self::BYTES.starts_with(start) {
            None
        } else {
            Some(0)
        }
    }
}
