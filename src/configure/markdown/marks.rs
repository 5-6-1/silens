//! The marks that carry no glyph, and the keys that must not eat them.
//!
//! `**bold**` is one bold word on the page: its four stars are not on screen at all. A Backspace at
//! the start of that word would take the last star and leave `**bold*`, which the parser reads as an
//! opened italic word — the page would restyle itself around a keypress the reader made in order to
//! delete a letter. So a deletion aimed at a mark lands on the nearest visible character instead,
//! and a word whose last letter goes takes its marks with it.
//!
//! Links and pictures are the exception: their brackets are the thing the reader edits, so a
//! deletion next to one is left to the ordinary path, which reveals the syntax as text.

use std::ops::Range;

use super::map::{self, Block, Run};

/// What a key does where a mark sits.
pub(super) enum Answer {
    /// The key is not about a mark: the ordinary path handles it.
    Ordinary,
    /// Nothing can happen here, and nothing should be written.
    Nothing,
    /// One edit, and the caret it leaves behind.
    Edit(Range<usize>, String),
}

/// The edit a Backspace at `at` makes when the byte before it is a mark.
pub(super) fn backspace(source: &str, at: usize) -> Answer {
    let blocks = map::blocks(source);
    let Some(target) = previous(source, at) else { return Answer::Ordinary };
    if visible(&blocks, target) {
        // The letter itself: it goes, and with it the marks when it was the word's only one.
        return match sole_letter(&blocks, target) {
            Some(run) => Answer::Edit(construct(source, &blocks, run), String::new()),
            None => Answer::Ordinary,
        };
    }
    if !is_mark(&blocks, target) || bordered_by_a_link(&blocks, target) {
        return Answer::Ordinary;
    }
    // The space of a list's marker is a mark by the same test, but it is not one of the marks that
    // carry a word: turning `- a` into `-a` is the marker's own job, and answering here first would
    // swallow the key.
    if super::prefix::degrade(source, at).is_some() {
        return Answer::Ordinary;
    }
    let Some(block) = block_of(&blocks, at) else { return Answer::Nothing };
    let last = block
        .runs
        .iter()
        .filter(|run| !run.source.is_empty() && run.source.end <= at)
        .max_by_key(|run| run.source.end);
    let Some(run) = last else { return Answer::Nothing };
    let Some(from) = previous(source, run.source.end) else { return Answer::Nothing };
    whole_or_char(source, &blocks, run, from..run.source.end)
}

/// The edit a Delete at `at` makes when the byte under the caret is a mark.
pub(super) fn delete(source: &str, at: usize) -> Answer {
    let blocks = map::blocks(source);
    if at >= source.len() {
        return Answer::Ordinary;
    }
    if visible(&blocks, at) {
        return match sole_letter(&blocks, at) {
            Some(run) => Answer::Edit(construct(source, &blocks, run), String::new()),
            None => Answer::Ordinary,
        };
    }
    if !is_mark(&blocks, at) || bordered_by_a_link(&blocks, at) {
        return Answer::Ordinary;
    }
    let Some(block) = block_of(&blocks, at) else { return Answer::Nothing };
    let first = block
        .runs
        .iter()
        .filter(|run| !run.source.is_empty() && run.source.start >= at)
        .min_by_key(|run| run.source.start);
    let Some(run) = first else { return Answer::Nothing };
    let Some(to) = next(source, run.source.start) else { return Answer::Nothing };
    whole_or_char(source, &blocks, run, run.source.start..to)
}

/// The bytes a selection deletion takes: the visible characters only, with the marks of a word
/// that loses every letter going with it.
///
/// Selecting `abcd` out of `**abcdef**` must leave `**ef**` — a bold word missing its first half —
/// not `ef` as plain text. The marks were never on screen, so they were never selected.
pub(super) fn selection(source: &str, span: &Range<usize>) -> Range<usize> {
    let blocks = map::blocks(source);
    let mut start = span.start.min(source.len());
    let mut end = span.end.min(source.len());
    while start < end && !visible(&blocks, start) {
        start = next(source, start).unwrap_or(end);
    }
    while end > start && !visible(&blocks, end - 1) {
        end = previous(source, end).unwrap_or(start);
    }
    for run in blocks.iter().flat_map(|block| &block.runs) {
        let inside = run.source.start >= start && run.source.end <= end;
        if inside && !is_plain(run) {
            // The word has no letters left, so its marks have nothing to belong to.
            let whole = construct(source, &blocks, run);
            start = start.min(whole.start);
            end = end.max(whole.end);
        }
    }
    start..end
}

/// The character just deleted, or the whole word when it was the word's last one.
fn whole_or_char(source: &str, blocks: &[Block], run: &Run, char: Range<usize>) -> Answer {
    let only = run.source.start == char.start && run.source.end == char.end;
    match only && !is_plain(run) {
        true => Answer::Edit(construct(source, blocks, run), String::new()),
        false => Answer::Edit(char, String::new()),
    }
}

/// The run `at` is the only visible character of, if it is one: `**a**` losing its `a` must not
/// leave two pairs of stars behind, which would read as an empty bold word.
fn sole_letter(blocks: &[Block], at: usize) -> Option<&Run> {
    blocks.iter().flat_map(|block| &block.runs).find(|run| {
        !is_plain(run)
            && run.source.start <= at
            && at < run.source.end
            && run.text.chars().count() == 1
    })
}

/// A word's own bytes together with the marks around them: `**bold**`, `~~gone~~`, `` `code` ``.
fn construct(source: &str, blocks: &[Block], run: &Run) -> Range<usize> {
    let mut start = run.source.start;
    while let Some(at) = previous(source, start) {
        if !is_mark(blocks, at) || starts_blank(source, at) {
            break;
        }
        start = at;
    }
    let mut end = run.source.end;
    while end < source.len() {
        if !is_mark(blocks, end) || starts_blank(source, end) {
            break;
        }
        end = next(source, end).unwrap_or(source.len());
    }
    start..end
}

fn starts_blank(source: &str, at: usize) -> bool {
    source.get(at..).and_then(|rest| rest.chars().next()).is_some_and(char::is_whitespace)
}

/// Whether a byte carries a glyph: it belongs to a run, so it is on screen.
fn visible(blocks: &[Block], at: usize) -> bool {
    blocks.iter().flat_map(|block| &block.runs).any(|run| run.source.contains(&at))
}

/// Whether a byte is a mark: inside a block, but on no run.
fn is_mark(blocks: &[Block], at: usize) -> bool {
    blocks.iter().any(|block| block.source.contains(&at)) && !visible(blocks, at)
}

/// Whether the mark belongs to a link or a picture, whose brackets the reader edits as text.
fn bordered_by_a_link(blocks: &[Block], at: usize) -> bool {
    blocks.iter().flat_map(|block| &block.runs).any(|run| {
        let before = run.source.start >= at && run.source.start <= at + 3;
        let after = run.source.end <= at + 3 && run.source.end >= at;
        (before || after) && (run.url.is_some() || run.picture.is_some())
    })
}

fn is_plain(run: &Run) -> bool {
    run.style == map::Style::Plain || run.url.is_some() || run.picture.is_some()
}

fn block_of(blocks: &[Block], at: usize) -> Option<&Block> {
    blocks.iter().find(|block| block.source.start <= at && at <= block.source.end)
}

/// The start of the character before `at`, if there is one.
fn previous(source: &str, at: usize) -> Option<usize> {
    let mut at = at.checked_sub(1)?;
    while at > 0 && !source.is_char_boundary(at) {
        at -= 1;
    }
    Some(at)
}

/// The end of the character at `at`, if there is one.
fn next(source: &str, at: usize) -> Option<usize> {
    if at >= source.len() {
        return None;
    }
    let mut end = at + 1;
    while end < source.len() && !source.is_char_boundary(end) {
        end += 1;
    }
    Some(end)
}

#[cfg(test)]
#[path = "marks_tests.rs"]
mod tests;
