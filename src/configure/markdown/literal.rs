//! The bytes the reader is typing, drawn as characters.
//!
//! A page that renders a mark the instant it is typed decides what the reader is still writing:
//! `**a` would become half a bold word. So the characters of one edit are shown as they are — only
//! them. An earlier `**粗体**` is already a bold word here, and it stays one while the reader types
//! somewhere else.
//!
//! A line that has no block yet is the other half of the same rule: Enter opens an empty list item,
//! and pulldown-cmark drops an empty bullet, so the page would have nothing to draw where the caret
//! now stands and the reader would see the previous frame instead of their own new line.

use std::ops::Range;

use super::map::{Block, Kind, Run, Style};
use crate::configure::Align;

/// Draw the bytes of one edit as characters, render everything else, and give a line that the parser
/// did not report a block of its own.
pub(crate) fn literal_span(blocks: &mut Vec<Block>, source: &str, lit: Range<usize>) {
    if lit.is_empty() {
        return;
    }
    let mut covered = false;
    for block in blocks.iter_mut() {
        // Half-open ranges: a block that merely ends where the edit begins is not the edit's block.
        if block.source.end <= lit.start || block.source.start >= lit.end {
            continue;
        }
        if block.task.is_some() || block.lang.is_some() {
            covered = true;
            continue;
        }
        covered = true;
        split(block, source, &lit);
        reveal(block, source, &lit);
    }
    if !covered {
        let block = line(source, lit.start);
        let at = blocks.partition_point(|other| other.source.start < block.source.start);
        blocks.insert(at, block);
    }
}

/// The bytes of the edit the block did not have a run for — an empty item Enter just opened sits
/// past the last run the parser reported — become a run of their own, so the reader sees them.
fn reveal(block: &mut Block, source: &str, lit: &Range<usize>) {
    let cover = lit.start.max(block.source.start)..lit.end.min(block.source.end);
    if cover.is_empty()
        || block
            .runs
            .iter()
            .any(|run| run.source.start <= cover.start && run.source.end >= cover.end)
    {
        return;
    }
    let text = source.get(cover.clone()).unwrap_or("").to_owned();
    block.runs.push(Run { text, source: cover, style: Style::Plain, url: None, picture: None });
}

/// One block's runs, cut at the edges of the edit: the typed bytes become plain characters, the runs
/// around them keep the style they were laid out with.
fn split(block: &mut Block, source: &str, lit: &Range<usize>) {
    let mut runs = Vec::with_capacity(block.runs.len() + 2);
    for run in block.runs.drain(..) {
        let span = run.source.clone();
        let plain = source.get(span.clone()).is_some_and(|text| text == run.text);
        if span.end <= lit.start || span.start >= lit.end || !plain {
            // Outside the edit, or a run the parser rewrote: keep it rendered, or as its own source
            // when it is the run the reader is typing into.
            if !plain && span.start < lit.end && span.end > lit.start {
                runs.push(Run {
                    text: source.get(span.clone()).unwrap_or("").to_owned(),
                    source: span,
                    style: Style::Plain,
                    url: None,
                    picture: None,
                });
            } else {
                runs.push(run);
            }
            continue;
        }
        let head = span.start..lit.start.min(span.end);
        let tail = lit.end.max(span.start).min(span.end)..span.end;
        for piece in [head, lit.start.max(span.start)..lit.end.min(span.end), tail] {
            if piece.is_empty() {
                continue;
            }
            let typed = piece.start >= lit.start && piece.end <= lit.end;
            runs.push(Run {
                text: source.get(piece.clone()).unwrap_or("").to_owned(),
                source: piece,
                style: if typed { Style::Plain } else { run.style },
                url: if typed { None } else { run.url.clone() },
                picture: None,
            });
        }
    }
    block.runs = runs;
}

/// The line the caret is on, as a paragraph of its own source.
fn line(source: &str, at: usize) -> Block {
    let start = source.get(..at).and_then(|text| text.rfind('\n')).map_or(0, |nl| nl + 1);
    let end =
        source.get(start..).and_then(|text| text.find('\n')).map_or(source.len(), |nl| start + nl);
    let text = source.get(start..end).unwrap_or("").to_owned();
    Block {
        kind: Kind::Paragraph,
        source: start..end,
        runs: vec![Run { text, source: start..end, style: Style::Plain, url: None, picture: None }],
        top: false,
        task: None,
        list: None,
        row: 0,
        column: 0,
        align: Align::Left,
        lang: None,
    }
}

#[cfg(test)]
mod tests {
    use super::super::map;
    use super::literal_span;

    #[test]
    fn an_empty_item_enter_opened_is_drawn_from_its_own_source() {
        // The parser reports one item `0..6` and a run for `一` only: the bullet Enter opened has
        // no run of its own, so the page would draw nothing where the caret now stands.
        let source = "- 一\n- \n";
        let mut blocks = map::blocks(source);
        // Enter appended `- \n` after the first item: bytes 6..8 are the new bullet.
        literal_span(&mut blocks, source, 6..8);
        let runs: Vec<_> = blocks.iter().flat_map(|block| block.runs.iter()).collect();
        assert!(
            runs.iter().any(|run| run.text == "- " && run.style == map::Style::Plain),
            "the new bullet is on the page: {runs:?}"
        );
    }
}
