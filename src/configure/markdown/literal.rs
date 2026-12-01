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
    // An empty range is a deletion at that byte: the reader took a character away and the marks
    // around what is left must not close up over it. `**a**` backspaced to `**a*` stays `**a*` on
    // screen, so the block that holds it is drawn as written, from `lit.start` on.
    if lit.is_empty() {
        let at = lit.start.min(source.len());
        // A deletion belongs to one block, not to the line it happens to sit on: a window that
        // grew to the whole line spilled over the break and drew the heading below it as `##`.
        let held =
            blocks.iter().find(|block| block.source.start < at && at <= block.source.end).or_else(
                || blocks.iter().find(|block| block.source.start <= at && at < block.source.end),
            );
        let Some(block) = held else { return };
        let span = block.source.clone();
        // An empty block has no bytes to draw as written, and recursing on it would never stop.
        if span.is_empty() {
            return;
        }
        // One line, not the whole block: a paragraph with a hard break in it is two lines on
        // screen, and a reader who deleted a character on the second one did not ask to see the
        // first one's marks.
        let line = line_at(source, &span, at);
        if line.is_empty() {
            return;
        }
        literal_span(blocks, source, line);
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

/// The bytes of the line `at` sits on, kept inside `block`: a break splits what the reader sees.
fn line_at(source: &str, block: &Range<usize>, at: usize) -> Range<usize> {
    let at = at.min(source.len());
    let start = source[..at].rfind('\n').map_or(block.start, |break_at| break_at + 1);
    let end = source[at..].find('\n').map_or(block.end, |break_at| at + break_at);
    start.max(block.start)..end.min(block.end)
}

/// One block's runs, with the edit's own bytes taken out of whatever the parser made of them.
///
/// A run that covers any of those bytes is dropped there — even a `Bold` one: the reader is still
/// writing `**a**`, so the word is not bold until they ask for a new projection.
fn split(block: &mut Block, source: &str, lit: &Range<usize>) {
    // A marker is structure, not text: the line drawn as written still shows its bullet or its
    // hashes as the marker it is, so the run of typed bytes starts after it.
    let content = super::prefix::marker(source, block.source.start)
        .map_or(block.source.start, |marker| marker.end);
    let typed = block.source.start.max(lit.start).max(content)..block.source.end.min(lit.end);
    if typed.is_empty() || !fits(source, &typed) {
        return;
    }
    let mut runs: Vec<Run> = Vec::with_capacity(block.runs.len() + 1);
    let mut inserted = false;
    for run in block.runs.drain(..) {
        let span = run.source.clone();
        if span.start >= typed.end && !inserted {
            runs.push(plain(source, typed.clone()));
            inserted = true;
        }
        if span.end <= typed.start || span.start >= typed.end {
            runs.push(run);
            continue;
        }
        let covered = source.get(span.clone()).is_some_and(|text| text == run.text);
        if covered {
            let head = span.start..typed.start.clamp(span.start, span.end);
            if !head.is_empty() && fits(source, &head) {
                runs.push(styled(source, &head, &run));
            }
        }
        if !inserted {
            runs.push(plain(source, typed.clone()));
            inserted = true;
        }
        if covered {
            let tail = typed.end.clamp(span.start, span.end)..span.end;
            if !tail.is_empty() && fits(source, &tail) {
                runs.push(styled(source, &tail, &run));
            }
        }
    }
    if !inserted {
        runs.push(plain(source, typed));
    }
    runs.sort_by_key(|run| run.source.start);
    block.runs = runs;
    hide_breaks(block, source);
}

/// A break written as a trailing backslash is not a character the reader reads: while the line is
/// drawn as written, the backslash that makes the break stays off the page, and the line it ends
/// is drawn as a line of its own instead of a newline inside one run.
fn hide_breaks(block: &mut Block, source: &str) {
    let mut runs: Vec<Run> = Vec::with_capacity(block.runs.len() + 2);
    for run in block.runs.drain(..) {
        // The backslash that spells a break is syntax, not a character: a run that ends with one
        // and is followed by the newline it makes is drawn without it.
        let mut run = run;
        let ends_the_line = source.get(run.source.end..).is_some_and(|rest| rest.starts_with('\n'))
            || run.source.end == source.len();
        if run.text.ends_with('\\') && ends_the_line {
            run.text.pop();
            run.source.end -= 1;
            if run.text.is_empty() {
                continue;
            }
        }
        // Only a run whose text is exactly its source bytes can be cut apart by byte offset. A
        // break the parser made is already a break, and its text is not what the file says there.
        let written = source.get(run.source.clone()).is_some_and(|text| text == run.text);
        if !written || !run.text.contains('\n') {
            runs.push(run);
            continue;
        }
        // A run drawn as written is its own source text, so a byte offset in the text is the same
        // offset in the file: the break and the backslash that spells it can be cut apart.
        let mut from = run.source.start;
        let mut piece = String::new();
        for (offset, letter) in run.text.char_indices() {
            let at = run.source.start + offset;
            if letter != '\n' {
                piece.push(letter);
                continue;
            }
            let spelled = piece.ends_with('\\');
            if spelled {
                piece.pop();
            }
            let end = match spelled {
                true => at - 1,
                false => at,
            };
            if !piece.is_empty() {
                let text = std::mem::take(&mut piece);
                runs.push(Run { text, source: from..end, ..run.clone() });
            }
            runs.push(super::breaks::run(at..at + 1));
            from = at + 1;
        }
        if !piece.is_empty() {
            runs.push(Run { text: piece, source: from..run.source.end, ..run.clone() });
        }
    }
    block.runs = runs;
}

/// A run of typed bytes: the characters as written, with no mark of their own.
fn plain(source: &str, span: Range<usize>) -> Run {
    Run {
        text: source.get(span.clone()).unwrap_or("").to_owned(),
        source: span,
        style: Style::Plain,
        url: None,
        picture: None,
    }
}

/// The part of `run` that lies outside the edit: same style, same target, its own bytes.
fn styled(source: &str, span: &Range<usize>, run: &Run) -> Run {
    Run {
        text: source.get(span.clone()).unwrap_or("").to_owned(),
        source: span.clone(),
        style: run.style,
        url: run.url.clone(),
        picture: None,
    }
}

/// Whether a range can be read out of `source` at all — its ends are on character boundaries.
fn fits(source: &str, span: &Range<usize>) -> bool {
    source.get(span.clone()).is_some()
}

#[cfg(test)]
#[path = "literal_tests.rs"]
mod tests;
