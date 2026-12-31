//! Capture the last painted window for `--cmd view`.
//!
//! The snapshot data and its JSON report live in `crate::view::view_snapshot`; this shell
//! adapter reads the active helix selection and document mapping into that neutral record.

use super::coords::{Column, Row as DocRow, Visual};
use super::doc::Doc;
use super::viewer::ViewSettings;
use super::viewer_hit::Canvas;
pub(crate) use crate::view::view_snapshot::{Line, Report, Snapshot, Span, cursor_of, reach};

/// Record this frame's window.
pub(crate) fn capture(
    _ui: &egui::Ui, doc: &Doc, canvas: &Canvas, settings: &ViewSettings<'_>, first: Visual,
    last: Visual,
) -> Snapshot {
    let mut snapshot = Snapshot {
        row_h: canvas.row_h,
        mode: match super::helix_state::frame_mode(settings.session.as_deref()) {
            super::helix::Mode::Normal => "normal",
            super::helix::Mode::Insert => "insert",
            super::helix::Mode::Select => "select",
        },
        ..Snapshot::default()
    };
    // The same one selection the band and the block are painted from.
    let primary = match super::helix_state::frame_selection(settings.session.as_deref()) {
        Some(sel) => (sel.primary.from(), sel.primary.cursor(doc)),
        None => match doc.selection() {
            Some((anchor, head)) => (anchor, cursor_of(doc, anchor, head)),
            None => (super::helix_state::buffer_caret(doc), super::helix_state::buffer_caret(doc)),
        },
    };
    let others: Vec<(usize, usize)> =
        super::helix_state::frame_others(settings.session.as_deref(), doc)
            .into_iter()
            .map(|range| (range.from(), cursor_of(doc, range.anchor, range.head)))
            .collect();
    let caret_at = primary.1;
    let (caret_line, caret_column) = doc.line_col(caret_at);
    let caret_visual =
        settings.mapping().visual_of_doc(doc, DocRow::of(caret_line), Column::of(caret_column));
    snapshot.caret =
        Some((caret_line, caret_column, caret_visual.get(), canvas.row_y(caret_visual)));
    for visual in first.get()..last.get() {
        let line = settings.mapping().row(Visual::of(visual)).get();
        let text = doc.line_text(line);
        let text = text.strip_suffix('\n').unwrap_or(&text).to_owned();
        let width = text.chars().count();
        let mut spans = Vec::new();
        if let Some((from, to)) = reach(doc, line, primary.0, primary.1, width) {
            spans.push(Span { kind: "sel", start: from, end: to });
        }
        for (anchor, cursor) in &others {
            if let Some((from, to)) = reach(doc, line, *anchor, *cursor, width) {
                spans.push(Span { kind: "other_sel", start: from, end: to });
            }
        }
        // The cursor cell itself: one character at the range's cursor, as hx paints it.
        if caret_line == line {
            let end = (caret_column + 1).min(width.max(caret_column + 1));
            spans.push(Span { kind: "caret", start: caret_column, end });
        }
        for (_, cursor) in &others {
            let (other_line, other_column) = doc.line_col(*cursor);
            if other_line == line {
                let end = (other_column + 1).min(width.max(other_column + 1));
                spans.push(Span { kind: "other_caret", start: other_column, end });
            }
        }
        snapshot.lines.push(Line { visual, doc_line: line, text, spans });
    }
    snapshot
}
