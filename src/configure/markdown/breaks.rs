//! A line break inside a paragraph, as a run the page can place.
//!
//! Markdown writes a break four ways — a trailing backslash, two trailing spaces, `<br>`, and a
//! bare newline — and the parser reports all four as an event of its own. The page draws each as a
//! rectangle with no glyph: the next run starts a new line, and the break keeps the room where the
//! line ended, so a click at the end of a line still lands on the line it closed.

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

/// Record a break where the estimator put it, and say whether the run was one.
///
/// The estimator and the drawing pass must agree about where a line ends, or the page's height
/// depends on which of them ran last.
pub(super) fn place(
    placed: &mut Vec<Drawn>, run: &Run, at: egui::Pos2, height: f32, block: usize,
) -> bool {
    match is_break(run) {
        true => {
            placed.push(drawn(run.clone(), at, height, block));
            true
        }
        false => false,
    }
}

#[cfg(test)]
#[path = "breaks_tests.rs"]
mod tests;
