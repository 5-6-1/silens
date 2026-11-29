//! The bytes the reader is typing, drawn as characters.
//!
//! A page that renders a mark the instant it is typed decides what the reader is still writing:
//! `**a` would become half a bold word. So the characters of one edit are shown as they are — only
//! them. An earlier `**粗体**` is already a bold word here, and it stays one while the reader types
//! somewhere else.

use std::ops::Range;

use super::map::{Block, Run, Style};

/// Draw the bytes of one edit as characters and render everything else.
pub(crate) fn literal_span(blocks: &mut [Block], source: &str, lit: Range<usize>) {
    if lit.is_empty() {
        return;
    }
    for block in blocks.iter_mut() {
        // Half-open ranges: a block that merely ends where the edit begins is not the edit's block.
        if block.source.end <= lit.start || block.source.start >= lit.end {
            continue;
        }
        if block.task.is_some() || block.lang.is_some() {
            continue;
        }
        split(block, source, &lit);
    }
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
        let middle = lit.start.max(span.start)..lit.end.min(span.end);
        // The edit's edges are byte offsets into text; a cut that lands inside a character would
        // hand the layout an empty string, so a run that cannot be cut is kept whole.
        if !fits(source, &head) || !fits(source, &middle) || !fits(source, &tail) {
            runs.push(run);
            continue;
        }
        for piece in [head, middle, tail] {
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

/// Whether a range can be read out of `source` at all — its ends are on character boundaries.
fn fits(source: &str, span: &Range<usize>) -> bool {
    source.get(span.clone()).is_some()
}
