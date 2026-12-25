//! The small pieces a block and a run are built from: an alignment, a push, a rule, a style.

use std::ops::Range;

use super::{Block, Kind, Run, Style};

/// `| ---: |` and friends; a column with no colons is left-aligned.
pub(super) fn alignment(side: pulldown_cmark::Alignment) -> crate::configure::Align {
    use pulldown_cmark::Alignment as Side;
    match side {
        Side::Center => crate::configure::Align::Center,
        Side::Right => crate::configure::Align::Right,
        Side::Left | Side::None => crate::configure::Align::Left,
    }
}

/// Hand a run to the innermost open block.
pub(super) fn push(blocks: &mut [Block], run: Run) {
    if let Some(block) = blocks.last_mut() {
        block.runs.push(run);
    }
}

/// A horizontal rule: no runs, but a line the page draws where the source wrote it.
pub(super) fn rule(source: Range<usize>, top: bool) -> Block {
    Block {
        kind: Kind::Rule,
        source,
        runs: Vec::new(),
        top,
        task: None,
        list: None,
        row: 0,
        column: 0,
        align: crate::configure::Align::Left,
        lang: None,
    }
}

/// The emphasis a run is drawn in: a code span overrides both markers, and a word written bold and
/// italic gets the face for both — one marker alone would drop half of what the source asks for.
pub(super) fn style_of(inline: &[Style]) -> Style {
    let bold = inline.contains(&Style::Bold);
    let italic = inline.contains(&Style::Italic);
    match (bold, italic) {
        (true, true) => Style::BoldItalic,
        _ => inline.last().copied().unwrap_or(Style::Plain),
    }
}

/// Drop the backticks a code span's range includes.
pub(super) fn trim_ticks(text: &str, range: Range<usize>) -> Range<usize> {
    let slice = &text[range.clone()];
    let lead = slice.len() - slice.trim_start_matches('`').len();
    let tail = slice.len() - slice.trim_end_matches('`').len();
    let start = range.start + lead;
    let end = (range.end - tail).max(start);
    start..end
}
