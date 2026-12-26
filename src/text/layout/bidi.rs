//! Paragraph direction and visual ordering, including mixed right-to-left and left-to-right runs.
//!
//! egui measures runs left to right, so paragraphs containing Arabic or Hebrew are reordered
//! before painting. This module implements UAX #9 paragraph direction (P2/P3, including RLM/LRM)
//! and produces visual runs through `unicode-bidi::BidiInfo::visual_runs`; the live viewer paints
//! mixed-direction lines from those runs. `reorder` remains a helper for all-RTL paragraphs whose
//! numbers must stay in reading order.

use unicode_bidi::{BidiClass, BidiInfo, Level};

/// The direction a paragraph is laid out in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Direction {
    Ltr,
    Rtl,
}

/// What one character says about the paragraph, if it says anything: only strong characters
/// decide, which is what P2 asks for.
fn strong_of(ch: char) -> Option<Direction> {
    match unicode_bidi::bidi_class(ch) {
        BidiClass::L => Some(Direction::Ltr),
        BidiClass::R | BidiClass::AL => Some(Direction::Rtl),
        _ => None,
    }
}

/// UAX #9 P2/P3: the first strong character sets the paragraph's direction, and a paragraph with
/// no strong character at all is left to right (P3's default, level 0).
///
/// The first strong character, not the majority: a Hebrew paragraph that opens with one English
/// word is still a Hebrew paragraph, and looking at counts would flip it back and forth as the
/// reader typed.
pub(crate) fn direction_of(text: &str) -> Direction {
    text.chars().find_map(strong_of).unwrap_or(Direction::Ltr)
}

/// Whether every strong character in `text` runs right to left.
///
/// `reorder` uses this to recognise paragraphs whose visual order is one reversal. A paragraph
/// with a Latin word or another strong left-to-right character is not pure and needs the
/// run-by-run path in [`visual_runs`].
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn is_pure_rtl(text: &str) -> bool {
    let mut strong = false;
    for ch in text.chars() {
        match strong_of(ch) {
            Some(Direction::Rtl) => strong = true,
            Some(Direction::Ltr) => return false,
            None => {}
        }
    }
    strong
}

/// One stretch of a paragraph that is drawn as a unit: a byte range of the *logical* text at one
/// embedding level. [`visual_runs`] returns these in visual order for mixed-direction lines, and
/// the painter shapes each run's own substring.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct Run {
    pub(crate) range: std::ops::Range<usize>,
    pub(crate) level: Level,
}

impl Run {
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn rtl(&self) -> bool {
        self.level.is_rtl()
    }
}

/// UAX #9's reordering, as something a painter can use: the runs of one paragraph in the order
/// they are drawn, left to right.
///
/// Each run names a range of the *logical* text, so the caller shapes the run's own substring and
/// gets Arabic's joining forms right — the reason a whole-paragraph reversal could not work. A
/// paragraph whose levels are all even comes back as one left-to-right run, which is the common
/// case and costs one shaping call.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn visual_runs(text: &str) -> Vec<Run> {
    let info = BidiInfo::new(text, None);
    let Some(paragraph) = info.paragraphs.first() else {
        return Vec::new();
    };
    let line = paragraph.range.clone();
    let (levels, runs) = info.visual_runs(paragraph, line);
    runs.into_iter().map(|range| Run { level: levels[range.start], range }).collect()
}

/// Whether a character belongs to a number for reordering: digits and the separators that sit
/// inside one. Level 2 keeps these left to right even inside a right-to-left paragraph, which is
/// why "1,234" must not come out as "432,1".
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn in_number(ch: char) -> bool {
    matches!(
        unicode_bidi::bidi_class(ch),
        BidiClass::EN | BidiClass::AN | BidiClass::ES | BidiClass::CS
    )
}

/// The characters of a right-to-left paragraph in the order they are drawn.
///
/// Level 1 reverses the paragraph; level 2 reverses each number back, so the digits inside read
/// left to right as they must. Returns `None` when the paragraph is not purely right to left, and
/// the caller keeps the text it had.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn reorder(text: &str) -> Option<String> {
    if !is_pure_rtl(text) {
        return None;
    }
    let reversed: Vec<char> = text.chars().rev().collect();
    let mut out = String::with_capacity(text.len());
    let mut index = 0;
    while index < reversed.len() {
        if in_number(reversed[index]) {
            let mut end = index;
            while end < reversed.len() && in_number(reversed[end]) {
                end += 1;
            }
            // Already reversed once above: reversing the run again restores reading order.
            out.extend(reversed[index..end].iter().rev());
            index = end;
        } else {
            out.push(reversed[index]);
            index += 1;
        }
    }
    Some(out)
}

#[cfg(test)]
#[path = "bidi_tests.rs"]
mod tests;

pub(crate) fn may_be_rtl(text: &str) -> bool {
    use unicode_bidi::BidiClass;
    text.chars().any(|c| matches!(unicode_bidi::bidi_class(c), BidiClass::R | BidiClass::AL))
}
