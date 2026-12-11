//! One line up, one line down, and a page of them: the vertical movements.
//!
//! Split out of `caret` so that file stays inside the line budget: these read the same
//! `flow::Drawn` rows, and a page move is just a line move repeated.

use super::caret::{byte_of, caret, near, run_of};
use super::flow::Drawn;

/// The character of a laid-out run at `x` on one of its rows.
fn at_row(galley: &egui::Galley, row: usize, x: f32) -> Option<usize> {
    let mut start = 0;
    for (index, placed) in galley.rows.iter().enumerate() {
        if index == row {
            return Some(start + placed.row.char_at(x - placed.pos.x).0);
        }
        start +=
            placed.row.char_count_excluding_newline().0 + usize::from(placed.ends_with_newline);
    }
    None
}

/// Which row of a laid-out run a y inside it falls on.
fn row_of(galley: &egui::Galley, y: f32) -> Option<usize> {
    galley
        .rows
        .iter()
        .position(|placed| y >= placed.pos.y && y <= placed.pos.y + placed.row.height())
}

/// The byte a line up from the caret, keeping the column as well as the page allows.
pub(crate) fn above(drawn: &[Drawn], source: &str, at: usize) -> Option<usize> {
    let rect = caret(drawn, source, at)?;
    let run = run_of(drawn, at)?;
    let x = rect.center().x - run.rect.min.x;
    if let Some(galley) = run.galley.as_ref()
        && let Some(row) = row_of(galley, rect.center().y - run.rect.min.y)
        && row > 0
    {
        return at_row(galley, row - 1, x).and_then(|index| byte_of(source, run, index));
    }
    let target = drawn
        .iter()
        .filter(|other| other.rect.bottom() <= run.rect.top() + 0.5)
        .max_by(|left, right| left.rect.bottom().total_cmp(&right.rect.bottom()))?;
    near(drawn, source, egui::pos2(rect.center().x, target.rect.center().y))
}

/// The byte a line down from the caret, keeping the column as well as the page allows.
pub(crate) fn below(drawn: &[Drawn], source: &str, at: usize) -> Option<usize> {
    let rect = caret(drawn, source, at)?;
    let run = run_of(drawn, at)?;
    let x = rect.center().x - run.rect.min.x;
    if let Some(galley) = run.galley.as_ref()
        && let Some(row) = row_of(galley, rect.center().y - run.rect.min.y)
        && row + 1 < galley.rows.len()
    {
        return at_row(galley, row + 1, x).and_then(|index| byte_of(source, run, index));
    }
    let target = drawn
        .iter()
        .filter(|other| other.rect.top() >= run.rect.bottom() - 0.5)
        .min_by(|left, right| left.rect.top().total_cmp(&right.rect.top()))?;
    near(drawn, source, egui::pos2(rect.center().x, target.rect.center().y))
}

/// The byte a page down or up from the caret: `rows` lines away, stopping at the end of the text.
///
/// A page key asks the question `below`/`above` answer, more than once: the page's own height says
/// how many rows that is, and repeating keeps the column, because every step already does.
pub(crate) fn page(drawn: &[Drawn], source: &str, at: usize, rows: usize, down: bool) -> usize {
    let mut at = at;
    for _ in 0..rows.max(1) {
        let step = if down { below(drawn, source, at) } else { above(drawn, source, at) };
        match step {
            Some(next) if next != at => at = next,
            _ => break,
        }
    }
    at
}
