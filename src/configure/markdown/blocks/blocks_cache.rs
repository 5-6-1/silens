//! The page's blocks, parsed once per text instead of once per frame.
//!
//! Most frames change no byte of the file: the wheel, the caret's blink, a press, a hover. Each of
//! those asked the parser for the same 593 blocks and 7 486 runs again — 3.2 ms for 188 KB of text,
//! which is the wheel's whole budget at 60 frames a second. The page therefore keeps the parse,
//! keyed on the text it came from: unchanged text gets the same allocation. Editing helpers
//! (`inline::marks`, `inline::prefix::structured`) and the page's unplaced fallback still call
//! `map::blocks` directly.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash as _, Hasher as _};
use std::rc::Rc;

use super::map;

/// The blocks of the last text parsed, together with a key for that text.
pub(crate) struct Blocks {
    /// Length and digest of the text the cached blocks were parsed from.
    key: Option<(usize, u64)>,
    cached: Option<Rc<Vec<map::Block>>>,
}

impl Blocks {
    pub(super) const fn new() -> Self {
        Self { key: None, cached: None }
    }

    /// The blocks `text` draws, parsed only when this is not the text parsed last.
    ///
    /// The `Rc` is what keeps this cheap: a frame hands the blocks to the drawing code and gets
    /// them back unchanged, so nothing is copied. A caller that must edit them — the literal span
    /// rewrites the runs it covers — asks `Rc::make_mut` for a copy and leaves the cache whole.
    pub(super) fn of(&mut self, text: &str) -> Rc<Vec<map::Block>> {
        let key = (text.len(), digest(text));
        if self.key != Some(key) {
            self.cached = Some(Rc::new(map::blocks(text)));
            self.key = Some(key);
        }
        match &self.cached {
            Some(blocks) => Rc::clone(blocks),
            // The text just parsed, so this branch is only reached if the parse is ever skipped;
            // an empty page draws nothing, which is the right thing to do with no blocks.
            None => Rc::new(Vec::new()),
        }
    }

    /// The blocks this frame draws: the text's blocks, with the bytes just typed shown as typed.
    ///
    /// The literal span rewrites the runs it covers, so it needs a buffer of its own; the cache
    /// keeps the blocks it parsed and hands out a copy only for the frame that has one.
    pub(super) fn drawn(
        &mut self, text: &str, literal: Option<std::ops::Range<usize>>,
    ) -> Rc<Vec<map::Block>> {
        let mut blocks = self.of(text);
        if let Some(lit) = literal {
            let written: &mut Vec<map::Block> = Rc::make_mut(&mut blocks);
            super::literal::literal_span(written, text, lit);
        }
        blocks
    }
}

/// A digest of `text`: 0.04 ms against the 3.2 ms parse it saves for 188 KB.
///
/// What it has to catch is any edit — a keystroke, an undo, a save that rewrote the file — and what
/// it must not do is cost enough to be worth avoiding. Two texts of one length colliding is a
/// 1-in-2^64 event, and the consequence is a page drawn from the previous text until the next edit.
fn digest(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_frame_with_the_same_text_reuses_the_parse() {
        let text = "# 标题\n\n段落。\n";
        let mut cache = Blocks::new();
        let first = cache.of(text);
        let second = cache.of(text);
        assert!(Rc::ptr_eq(&first, &second), "the same text was parsed twice");
        assert_eq!(first.len(), map::blocks(text).len());
    }

    #[test]
    fn changed_text_is_parsed_again() {
        let mut cache = Blocks::new();
        let first = cache.of("# 一\n");
        let second = cache.of("# 一\n\n新段落。\n");
        assert!(!Rc::ptr_eq(&first, &second), "an edit kept the old blocks");
        assert_eq!(second.len(), map::blocks("# 一\n\n新段落。\n").len());
    }

    #[test]
    fn a_reader_of_the_copy_cannot_write_through_to_the_cache() {
        let text = "# 标题\n";
        let mut cache = Blocks::new();
        let first = cache.of(text);
        let mut copy = cache.of(text);
        Rc::make_mut(&mut copy).clear();
        assert!(copy.is_empty());
        assert!(!first.is_empty(), "the cache was written through");
        assert_eq!(cache.of(text).len(), first.len());
    }
}
