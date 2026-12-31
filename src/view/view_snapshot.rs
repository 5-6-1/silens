//! What the last frame painted, read back as data.
//!
//! The reader asked for an eyepiece: `--cmd view` reports the window it is looking at — the text
//! on each visible row, which parts of it are selected, where the primary cursor is and where the
//! other cursors are — so a drawing bug can be asserted instead of argued about. It is built from
//! the same mapping and geometry the painters use, so it describes the screen, not the model.
//! The report belongs to the tab that painted it; `--cmd view` reads the active tab's report.

use crate::doc_model::doc::Doc;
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

/// What a tab's last frame painted, owned by that tab.
pub(crate) struct Report {
    page: String,
    snapshot: Option<Snapshot>,
}

impl Default for Report {
    fn default() -> Self {
        Self { page: i18n::t("page-text"), snapshot: None }
    }
}

impl Report {
    /// Name the page the frame is about to draw.
    ///
    /// A rendered page paints rows no text snapshot can describe, so the rows of the text tab that
    /// was there before are dropped: `--cmd view` on a table used to hand back a picture of a
    /// different document, which is worse than no picture.
    pub(crate) fn note_page(&mut self, page: &str) {
        if self.page != page {
            self.page = page.to_owned();
            self.snapshot = None;
        }
    }

    /// Record what this frame painted on the text view.
    pub(crate) fn record(&mut self, snapshot: Snapshot) {
        self.snapshot = Some(snapshot);
    }

    /// The snapshot as JSON, one object per line so a reader can grep it.
    pub(crate) fn json(&self) -> String {
        let page = self.page.as_str();
        let Some(snapshot) = &self.snapshot else {
            if page != i18n::t("page-text") {
                return format!("{{\"page\":{},\"rows\":[]}}\n", serde_text(page));
            }
            return "error: no frame has been drawn yet\n".to_owned();
        };
        let mut out = String::new();
        out.push_str(&format!(
            "{{\"page\":{},\"mode\":\"{}\",\"row_h\":{},\"caret\":{},\"rows\":[\n",
            serde_text(page),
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
}

impl crate::App {
    /// `--cmd view` for the active tab: the frame that tab painted last.
    pub(crate) fn view_report(&self) -> String {
        self.state.get(self.active).map_or_else(
            || "error: no frame has been drawn yet\n".to_owned(),
            |state| state.view.report.json(),
        )
    }
}

/// The character a range's cursor sits on, hx's `Range::cursor`.
pub(crate) fn cursor_of(doc: &Doc, anchor: usize, head: usize) -> usize {
    if head > anchor { doc.prev_char(head) } else { head }
}

/// Where a range covers a row, as `(start_column, end_column)` in display columns, or `None`.
pub(crate) fn reach(
    doc: &Doc, line: usize, start: usize, end: usize, width: usize,
) -> Option<(usize, usize)> {
    let (from_line, from_column) = doc.line_col(start);
    let (to_line, to_column) = doc.line_col(end);
    if line < from_line || line > to_line {
        return None;
    }
    let from = if line == from_line { from_column.min(width) } else { 0 };
    let to = if line == to_line { to_column.min(width) } else { width };
    (to > from).then_some((from, to))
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
