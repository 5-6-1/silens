//! What the last frame painted, read back as data.
//!
//! The reader asked for an eyepiece: `--cmd view` reports the window it is looking at — the text
//! on each visible row, which parts of it are selected, where the primary cursor is and where the
//! other cursors are — so a drawing bug can be asserted instead of argued about. It is built from
//! the same mapping and geometry the painters use, so it describes the screen, not the model.
//! `capture` runs on every frame of the text view; `json()` is read on demand by `--cmd view`.

use super::coords::{Column, Row as DocRow, Visual};
use super::doc::Doc;
use super::viewer::ViewSettings;
use super::viewer_hit::Canvas;
use crate::i18n;

/// One run of one row, in display columns.
#[derive(Clone)]
pub(crate) struct Span {
    /// `sel`, `other_sel`, `caret` or `other_caret`.
    pub(crate) kind: &'static str,
    pub(crate) start: usize,
    pub(crate) end: usize,
}

/// One painted row.
#[derive(Clone)]
pub(crate) struct Line {
    /// 0-based visual row that was drawn.
    pub(crate) visual: usize,
    /// 0-based document line.
    pub(crate) doc_line: usize,
    pub(crate) text: String,
    pub(crate) spans: Vec<Span>,
}

/// The window as it was drawn.
#[derive(Clone, Default)]
pub(crate) struct Snapshot {
    pub(crate) lines: Vec<Line>,
    /// `(line, column, visual, y)` of the primary cursor cell, 0-based line and column.
    pub(crate) caret: Option<(usize, usize, usize, f32)>,
    pub(crate) row_h: f32,
    pub(crate) mode: &'static str,
}

fn id() -> egui::Id {
    egui::Id::unique("silens/view")
}

fn page_id() -> egui::Id {
    egui::Id::unique("silens/view-page")
}

/// Name the page the frame is about to draw.
///
/// A rendered page paints rows no text snapshot can describe, so the rows of the text tab that
/// was there before are dropped: `--cmd view` on a table used to hand back a picture of a
/// different document, which is worse than no picture.
pub(crate) fn note_page(ctx: &egui::Context, page: &str) {
    ctx.data_mut(|data| {
        let changed = data.get_temp::<String>(page_id()).as_deref() != Some(page);
        data.insert_temp(page_id(), page.to_owned());
        if changed {
            data.remove::<Snapshot>(id());
        }
    });
}

/// The character a range's cursor sits on, hx's `Range::cursor`.
fn cursor_of(doc: &Doc, anchor: usize, head: usize) -> usize {
    if head > anchor { doc.prev_char(head) } else { head }
}

/// Where a range covers a row, as `(start_column, end_column)` in display columns, or `None`.
fn reach(doc: &Doc, line: usize, start: usize, end: usize, width: usize) -> Option<(usize, usize)> {
    let (from_line, from_column) = doc.line_col(start);
    let (to_line, to_column) = doc.line_col(end);
    if line < from_line || line > to_line {
        return None;
    }
    let from = if line == from_line { from_column.min(width) } else { 0 };
    let to = if line == to_line { to_column.min(width) } else { width };
    (to > from).then_some((from, to))
}

/// Record this frame's window.
pub(crate) fn capture(
    ui: &egui::Ui, doc: &Doc, canvas: &Canvas, settings: &ViewSettings<'_>, first: Visual,
    last: Visual,
) {
    let mut snapshot = Snapshot {
        row_h: canvas.row_h,
        mode: match super::helix_run::current_mode(ui.ctx()) {
            super::helix::Mode::Normal => "normal",
            super::helix::Mode::Insert => "insert",
            super::helix::Mode::Select => "select",
        },
        ..Snapshot::default()
    };
    // The same one selection the band and the block are painted from.
    let primary = match super::helix_state::selection(ui.ctx()) {
        Some(sel) => (sel.primary.from(), sel.primary.cursor(doc)),
        None => match doc.selection() {
            Some((anchor, head)) => (anchor, cursor_of(doc, anchor, head)),
            None => (super::helix_state::buffer_caret(doc), super::helix_state::buffer_caret(doc)),
        },
    };
    let others: Vec<(usize, usize)> = super::helix_run::others(ui.ctx())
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
    ui.ctx().data_mut(|data| data.insert_temp(id(), snapshot));
}

/// The snapshot as JSON, one object per line so a reader can grep it.
pub(crate) fn json(ctx: &egui::Context) -> String {
    let page =
        ctx.data(|data| data.get_temp::<String>(page_id())).unwrap_or_else(|| i18n::t("page-text"));
    let Some(snapshot) = ctx.data(|data| data.get_temp::<Snapshot>(id())) else {
        if page != i18n::t("page-text") {
            return format!("{{\"page\":{},\"rows\":[]}}\n", serde_text(&page));
        }
        return "error: no frame has been drawn yet\n".to_owned();
    };
    let mut out = String::new();
    out.push_str(&format!(
        "{{\"page\":{},\"mode\":\"{}\",\"row_h\":{},\"caret\":{},\"rows\":[\n",
        serde_text(&page),
        snapshot.mode,
        snapshot.row_h,
        match snapshot.caret {
            Some((line, column, visual, y)) => format!(
                "{{\"line\":{},\"column\":{},\"visual\":{},\"y\":{y:.1}}}",
                line + 1,
                column + 1,
                visual
            ),
            None => "null".to_owned(),
        }
    ));
    for (index, line) in snapshot.lines.iter().enumerate() {
        let spans: Vec<String> = line
            .spans
            .iter()
            .map(|span| {
                format!(
                    "{{\"kind\":\"{}\",\"start\":{},\"end\":{}}}",
                    span.kind, span.start, span.end
                )
            })
            .collect();
        out.push_str(&format!(
            "{{\"visual\":{},\"line\":{},\"text\":{},\"spans\":[{}]}}{}\n",
            line.visual,
            line.doc_line + 1,
            serde_text(&line.text),
            spans.join(","),
            if index + 1 == snapshot.lines.len() { "" } else { "," }
        ));
    }
    out.push_str("]}\n");
    out
}

/// A JSON string, escaped enough for a row of text.
fn serde_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
#[path = "view_snapshot_tests.rs"]
mod tests;
