//! A line break inside a paragraph, as a run the page can place.
//!
//! Markdown writes a break four ways — a trailing backslash, two trailing spaces, `<br>`, and a
//! bare newline. The parser reports hard and soft breaks itself; raw `<br>` arrives as inline HTML
//! and is tagged here, and a trailing backslash at a paragraph end is promoted by `trailing()`.
//! The page draws each as a rectangle with no glyph: the next run starts a new line, and the break
//! keeps the room where the line ended, so a click at the end still lands on the line it closed.

use std::ops::Range;

use super::flow::Drawn;
use super::map::{self, Run, Style};

/// The run a line break contributes: one newline, no glyph, the source bytes it was written in.
pub(super) fn run(source: Range<usize>) -> Run {
    Run { source, text: "\n".to_owned(), style: Style::Plain, url: None, picture: None }
}

/// Whether a run is a line break rather than a word.
pub(super) fn is_break(run: &Run) -> bool {
    run.text == "\n"
}

/// Whether an inline HTML event is one of the tags that means "end the line here".
pub(super) fn tagged(html: &str) -> bool {
    let tag = html.trim().trim_start_matches('<').trim_end_matches('>').trim_end_matches('/');
    tag.eq_ignore_ascii_case("br")
}

/// Record a break in the block that is open, if any: a break between paragraphs draws nothing.
pub(super) fn add(blocks: &mut [map::Block], open: &[map::Kind], source: Range<usize>) {
    if open.is_empty() {
        return;
    }
    if let Some(block) = blocks.last_mut() {
        block.runs.push(run(source));
    }
}

/// A backslash at the very end of a paragraph spells a break the parser did not report.
///
/// `abc\` at the end of the file, or just before the blank line that ends the paragraph, is a hard
/// break in Markdown — but the parser only hands one over when another line follows it. The
/// backslash then stays inside the text, where the page would draw it as a character.
pub(super) fn trailing(blocks: &mut [map::Block], source: &str) {
    for block in blocks.iter_mut() {
        // Inside a fence a backslash is a character of the code; a heading and a cell hold one
        // line, so neither can end on a break.
        if matches!(block.kind, map::Kind::Code | map::Kind::Heading(_) | map::Kind::TableCell) {
            continue;
        }
        let Some(last) = block.runs.last_mut() else { continue };
        if !last.text.ends_with('\\') {
            continue;
        }
        // `abc\\` ends with a backslash the reader escaped: only an odd run of them spells a break.
        let written = source.get(..last.source.end).unwrap_or("");
        if written.chars().rev().take_while(|letter| *letter == '\\').count() % 2 == 0 {
            continue;
        }
        let after = source.get(last.source.end..).unwrap_or("");
        if !after.is_empty() && !after.starts_with('\n') {
            continue;
        }
        let at = last.source.end - 1;
        last.text.pop();
        last.source.end -= 1;
        if last.text.is_empty() {
            block.runs.pop();
        }
        block.runs.push(run(at..at + 1));
    }
}

/// Where the line after a break starts: below the tallest glyph of the line just closed.
pub(super) fn below(placed: &[Drawn], block: usize, fallback: f32) -> f32 {
    placed
        .iter()
        .filter(|run| run.block == block)
        .map(|run| run.rect.bottom())
        .fold(fallback, f32::max)
}

/// A break's place on the page: no width, one line tall, at the end of the line it closed.
pub(super) fn drawn(run: Run, at: egui::Pos2, height: f32, block: usize) -> Drawn {
    let rect = egui::Rect::from_min_size(at, egui::vec2(0.0, height));
    Drawn { run, rect, block, galley: None, cell: None }
}

#[cfg(test)]
#[path = "breaks_tests.rs"]
mod tests;
