//! The text a document had when it was loaded or last saved.
//!
//! The single input to "未保存": a length and a hash, because comparing the text on every
//! keystroke would cost a full pass over a 150 MB buffer.

/// A document's text as it was loaded or last saved.
///
/// A length and a hash, because comparing the text on every keystroke would cost a full pass
/// over a 150 MB buffer. The length rules out most differences; the hash settles the one case
/// that matters — an undo that brought the text back.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(crate) struct Snapshot {
    pub(crate) hash: u64,
    pub(crate) len: usize,
}

impl Snapshot {
    pub(crate) fn of(text: &str) -> Self {
        Self { hash: crate::text_hash(text), len: text.len() }
    }

    /// Whether `(len, hash)` is this snapshot's text.
    pub(crate) fn matches(&self, len: usize, hash: u64) -> bool {
        self.len == len && self.hash == hash
    }

    /// Whether `doc` differs from `self`: the one judgement behind "未保存".
    ///
    /// A different length cannot be the saved text, so only a length match is worth hashing —
    /// an undo back to the original is exactly that case.
    pub(crate) fn differs_from(&self, doc: &crate::app::doc::Doc) -> bool {
        if doc.len() != self.len {
            return true;
        }
        !self.matches(doc.len(), crate::text_hash(&doc.text()))
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_snapshot_recognises_its_own_text_and_nothing_else() {
        let saved = Snapshot::of("abc");
        assert!(saved.matches(3, crate::text_hash("abc")));
        assert!(!saved.matches(3, crate::text_hash("abd")), "same length, other text");
        assert!(!saved.matches(2, crate::text_hash("ab")), "other length");
        assert!(!saved.matches(3, crate::text_hash("abc\n")), "a trailing newline counts");
    }
}
