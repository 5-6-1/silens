//! CSV / TSV renderer: delimiter-separated text as a striped, scrollable table.
//!
//! Zero dependencies: the delimiter comes from the suffix (`,` for csv, tab for
//! tsv/tab) and the parser handles quoted fields (`""` escaping) and CRLF.

use egui::{RichText, Ui};

use super::{Identity, Parameter, Render, RenderConfigure, View};
use crate::configure::Command;
use just_open::types::document::{Document, Ty};
use measure::summary;
use parse::{fingerprint, parse};

mod measure;
mod parse;

mod follow;

/// Keep the table responsive: a Grid lays out every cell it is given.
const MAX_ROWS: usize = 5_000;

pub struct CsvRender {
    /// (column, ascending) chosen by clicking a header.
    sort: Option<(usize, bool)>,
    /// The cell under the pointer's last click, in *display* order so a copy matches
    /// what the reader sees.
    selected: Option<(usize, usize)>,
    /// The cell opened for typing, in display order, with the text being typed.
    editing: Option<(usize, usize, String)>,
    /// The width the cells ask for, kept until the text (or the chosen size) changes: measuring
    /// every cell of a long table on every frame would cost more than drawing it.
    measured: Option<((u64, u32), f32)>,
    /// Give the cell editor the keyboard on the frame after it opens.
    focus: bool,
    /// The parse is the expensive part of a frame: keep it until the text changes.
    parsed: Option<(u64, Vec<Vec<String>>)>,
    /// A width the reader dragged the source column to, in points.
    compare_width: Option<f32>,
    /// The first row the table drew last frame: the record at its top edge, for the source column.
    note: Option<usize>,
    /// The line the column was last put at, so a page that has not moved does not push it back.
    followed_line: Option<usize>,
}

/// Height of the header row: a fixed number, so the first data row sits where it always did.
pub(crate) const HEADER_HEIGHT: f32 = 24.0;

/// The row-number column. Wide enough for four digits at the table's own size and no more: a
/// record's number is a handle, not a value.
pub(crate) const ROW_NUMBER_WIDTH: f32 = 36.0;

/// Minimum width of a column. The first column is a label and gets more room than the rest.
pub(crate) fn column_min_width(index: usize) -> f32 {
    if index == 0 { 72.0 } else { 64.0 }
}

mod draw;

/// Claims the delimiter-separated suffixes.
#[derive(Clone, Copy, Debug, Default)]
pub struct CsvConfigure;

impl Identity for CsvConfigure {
    fn name(&self) -> &'static str {
        "表格"
    }

    fn suit(&self) -> &'static [&'static str] {
        &["csv", "tsv", "tab", "psv"]
    }

    /// The table edits, so a tab of it opens on its editing side.
    fn aspect(&self) -> crate::configure::Aspect {
        crate::configure::Aspect::Edit
    }
}

// The table is the editing side: a cell is changed where it is drawn, and the shell makes the
// one undo step out of the bytes that come back.
impl crate::configure::Configure for CsvConfigure {
    fn editable(&self) -> bool {
        true
    }

    /// The grid drops the commas and the quotes; the bytes beside it still have them.
    fn companion(&self) -> crate::app::view::companion::Companion {
        crate::app::view::companion::Companion::Source
    }
}

impl RenderConfigure for CsvConfigure {
    // A table is a page: there is no line and column on the screen, only a cell.
    fn is_page(&self) -> bool {
        true
    }

    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(CsvRender {
            sort: None,
            selected: None,
            editing: None,
            measured: None,
            focus: false,
            parsed: None,
            compare_width: None,
            note: None,
            followed_line: None,
        }))
    }

    fn opens_rendered(&self) -> bool {
        true
    }

    fn parameters(&self) -> Vec<Parameter> {
        // The grid can be shown beside its own bytes, so the column is this configuration's
        // switch to offer: the shell has no business deciding which pages can mirror a file.
        let mut parameters = super::typography_parameters();
        parameters.push(super::typography::compare_parameter());
        parameters
    }
}

#[cfg(test)]
mod tests;
