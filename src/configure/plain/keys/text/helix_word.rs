//! Word motions, transliterated from `helix-core/src/movement.rs` (hx 25.07.1).
//!
//! [`word_move`], [`Chars::range_to_target`], [`reached_target`] and the two boundary predicates
//! keep the names they have upstream so this reads next to the original. Two deviations are forced
//! by what this crate carries:
//!
//! * helix counts character indices (`idx + 1`); a [`Range`] here counts bytes, so every step is
//!   [`Doc::prev_char`] / [`Doc::next_char`]. On a mapped (read-only large-file) body those
//!   helpers currently step one byte at a time rather than snapping to character boundaries.
//! * helix steps over grapheme clusters; without `unicode-segmentation` a cluster is walked one
//!   scalar at a time, which only matters for combining marks.
//!
//! A word motion keeps the width hx gives it: `b` from the `w` of "two" puts the cursor on the `t`
//! but the range still covers "tw", which is why `d` right after removes two bytes.
use super::doc::Doc;
use super::helix::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WordMotionTarget {
    NextWordStart,
    NextWordEnd,
    PrevWordStart,
    NextLongWordStart,
    NextLongWordEnd,
    PrevLongWordStart,
}

impl WordMotionTarget {
    fn is_prev(self) -> bool {
        matches!(self, Self::PrevWordStart | Self::PrevLongWordStart)
    }
}

/// hx asks `unicode-general-category`; this crate does not carry it, so the split is ASCII plus the
/// CJK and fullwidth punctuation a Chinese document actually uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Category {
    Eol,
    Whitespace,
    Word,
    Punctuation,
    Unknown,
}

fn categorize_char(ch: char) -> Category {
    if is_eol(ch) {
        Category::Eol
    } else if is_whitespace(ch) {
        Category::Whitespace
    } else if ch.is_alphanumeric() || ch == '_' {
        Category::Word
    } else if is_punctuation(ch) {
        Category::Punctuation
    } else {
        Category::Unknown
    }
}

fn is_punctuation(ch: char) -> bool {
    ch.is_ascii_punctuation()
        || matches!(ch,
            '\u{3001}'..='\u{3003}' | '\u{3008}'..='\u{3011}' | '\u{3014}'..='\u{301F}'
            | '\u{FF01}'..='\u{FF0F}' | '\u{FF1A}'..='\u{FF20}' | '\u{FF3B}'..='\u{FF40}'
            | '\u{FF5B}'..='\u{FF65}' | '\u{2018}'..='\u{201F}' | '\u{2026}' | '\u{2014}')
}

pub(crate) fn is_whitespace(ch: char) -> bool {
    matches!(
        ch,
        '\t' | ' ' | '\u{A0}' | '\u{180E}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{FEFF}'
    ) || ('\u{2000}'..='\u{200B}').contains(&ch)
}

pub(crate) fn is_eol(ch: char) -> bool {
    ch == '\n' || ch == '\r'
}

/// hx's `char_is_word`: a character that belongs to a word rather than being a blank or a mark.
///
/// `*` asks this to decide whether a selection sits on a whole word
/// (`search_selection_detect_word_boundaries`).
pub(crate) fn is_word(ch: char) -> bool {
    !is_blank(ch) && !is_punctuation(ch)
}

/// What hx spells `ch.is_whitespace()`, which counts line endings as blanks too.
fn is_blank(ch: char) -> bool {
    is_whitespace(ch) || is_eol(ch)
}

pub(crate) fn char_at(doc: &Doc, at: usize) -> char {
    doc.slice(at, doc.next_char(at)).chars().next().unwrap_or('\0')
}

/// `word_move`'s two predicates, unchanged.
fn is_word_boundary(a: char, b: char) -> bool {
    categorize_char(a) != categorize_char(b)
}

fn is_long_word_boundary(a: char, b: char) -> bool {
    match (categorize_char(a), categorize_char(b)) {
        (Category::Word, Category::Punctuation) | (Category::Punctuation, Category::Word) => false,
        (a, b) => a != b,
    }
}

/// `RopeSlice::chars_at(pos)`: a cursor and the direction it walks in.
struct Chars<'a> {
    doc: &'a Doc,
    at: usize,
    reversed: bool,
}

impl<'a> Chars<'a> {
    fn new(doc: &'a Doc, at: usize) -> Self {
        Self { doc, at, reversed: false }
    }

    fn reverse(&mut self) {
        self.reversed = !self.reversed;
    }

    /// `Iterator::next` in the direction `reverse` chose.
    fn next(&mut self) -> Option<char> {
        if self.reversed {
            if self.at == 0 {
                return None;
            }
            self.at = self.doc.prev_char(self.at);
        } else {
            if self.at >= self.doc.len() {
                return None;
            }
            let ch = char_at(self.doc, self.at);
            self.at = self.doc.next_char(self.at);
            return Some(ch);
        }
        Some(char_at(self.doc, self.at))
    }

    /// The character the other end would hand out next.
    fn prev(&mut self) -> Option<char> {
        if self.reversed {
            if self.at >= self.doc.len() {
                return None;
            }
            let ch = char_at(self.doc, self.at);
            self.at = self.doc.next_char(self.at);
            Some(ch)
        } else {
            if self.at == 0 {
                return None;
            }
            self.at = self.doc.prev_char(self.at);
            Some(char_at(self.doc, self.at))
        }
    }

    /// hx's `CharHelpers::range_to_target`, line for line.
    fn range_to_target(&mut self, target: WordMotionTarget, origin: Range) -> Range {
        let is_prev = target.is_prev();
        if is_prev {
            self.reverse();
        }
        // hx advances a character index; here a byte offset moves by one scalar.
        let doc = self.doc;
        let step = |head: &mut usize| {
            *head = if is_prev { doc.prev_char(*head) } else { doc.next_char(*head) };
        };

        let mut anchor = origin.anchor;
        let mut head = origin.head;
        let mut prev_ch = {
            let ch = self.prev();
            if ch.is_some() {
                self.next();
            }
            ch
        };

        // Skip any initial newline characters.
        while let Some(ch) = self.next() {
            if is_eol(ch) {
                prev_ch = Some(ch);
                step(&mut head);
            } else {
                self.prev();
                break;
            }
        }
        if prev_ch.map(is_eol).unwrap_or(false) {
            anchor = head;
        }

        // Find the target position. The anchor only moves while the head is still on the boundary
        // it started on: a motion out of the middle of a word keeps the anchor where it was.
        let head_start = head;
        while let Some(next_ch) = self.next() {
            let hit = match prev_ch {
                None => true,
                Some(prev_ch) => reached_target(target, prev_ch, next_ch),
            };
            if hit {
                if head == head_start {
                    anchor = head;
                } else {
                    break;
                }
            }
            prev_ch = Some(next_ch);
            step(&mut head);
        }

        if is_prev {
            self.reverse();
        }
        Range::new(anchor, head)
    }
}

fn reached_target(target: WordMotionTarget, prev_ch: char, next_ch: char) -> bool {
    match target {
        WordMotionTarget::NextWordStart => {
            is_word_boundary(prev_ch, next_ch) && (is_eol(next_ch) || !is_blank(next_ch))
        }
        WordMotionTarget::NextWordEnd | WordMotionTarget::PrevWordStart => {
            is_word_boundary(prev_ch, next_ch) && (!is_blank(prev_ch) || is_eol(next_ch))
        }
        WordMotionTarget::NextLongWordStart => {
            is_long_word_boundary(prev_ch, next_ch) && (is_eol(next_ch) || !is_blank(next_ch))
        }
        WordMotionTarget::NextLongWordEnd | WordMotionTarget::PrevLongWordStart => {
            is_long_word_boundary(prev_ch, next_ch) && (!is_blank(prev_ch) || is_eol(next_ch))
        }
    }
}

/// hx's `word_move`: one word unit per count, stopping early when the range stops changing.
pub(crate) fn word_move(doc: &Doc, range: Range, count: usize, target: WordMotionTarget) -> Range {
    let is_prev = target.is_prev();

    // Special-case early-out.
    if (is_prev && range.head == 0) || (!is_prev && range.head == doc.len()) {
        return range;
    }

    // Block-cursor semantics first, and the anchor a forward/backward motion starts from.
    let start_range = if is_prev {
        if range.anchor < range.head {
            Range::new(range.head, doc.prev_char(range.head))
        } else {
            Range::new(doc.next_char(range.head), range.head)
        }
    } else if range.anchor < range.head {
        Range::new(doc.prev_char(range.head), range.head)
    } else {
        Range::new(range.head, doc.next_char(range.head))
    };

    let mut range = start_range;
    for _ in 0..count {
        let next_range = Chars::new(doc, range.head).range_to_target(target, range);
        if range == next_range {
            break;
        }
        range = next_range;
    }
    range
}

#[cfg(test)]
#[path = "helix_word_tests.rs"]
mod start_tests;

#[cfg(test)]
#[path = "helix_word_end_tests.rs"]
mod end_tests;

#[cfg(test)]
#[path = "helix_word_long_tests.rs"]
mod long_tests;
