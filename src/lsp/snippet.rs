//! Filling in the placeholders of an accepted format-2 completion.
//!
//! The editor owns the text as usual. This layer remembers where each field and mirror lives,
//! replaces the active field as one undo step, and moves between fields with Tab and Shift+Tab.
//! Leaving snippet mode keeps whatever is already in the document.

use super::features::SnippetStop;
use crate::App;
use crate::app::edit::doc::Doc;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, Debug)]
struct Field {
    /// Primary occurrence first, then mirrors in document order.
    ranges: Vec<(usize, usize)>,
}

#[derive(Debug)]
pub(crate) struct SnippetSession {
    path: PathBuf,
    fields: Vec<Field>,
    current: usize,
    /// The active field's stored default is selected and will be replaced by typing.
    selected: bool,
    final_at: Option<usize>,
    end: usize,
    /// This session opened the document's explicit undo group and must close it.
    owns_undo: bool,
}

impl SnippetSession {
    pub(crate) fn is_for(&self, path: &std::path::Path) -> bool {
        self.path == path
    }

    pub(crate) fn begin(
        stops: &[SnippetStop], base: usize, inserted: usize, path: PathBuf,
    ) -> Option<Self> {
        let mut groups: BTreeMap<usize, Vec<(usize, usize, bool)>> = BTreeMap::new();
        for stop in stops {
            let start = stop.start.min(inserted);
            let end = stop.end.min(inserted).max(start);
            groups.entry(stop.index).or_default().push((
                base.saturating_add(start),
                base.saturating_add(end),
                stop.primary,
            ));
        }
        let final_at = groups.get(&0).and_then(|ranges| ranges.iter().map(|r| r.0).min());
        let mut fields = Vec::new();
        for (index, mut ranges) in groups {
            if index == 0 {
                continue;
            }
            ranges.sort_by_key(|r| (r.0, r.1));
            if !ranges.first().is_some_and(|r| r.2) {
                return None;
            }
            if ranges.windows(2).any(|pair| (pair[0].0, pair[0].1) == (pair[1].0, pair[1].1)) {
                return None;
            }
            fields.push(Field { ranges: ranges.into_iter().map(|r| (r.0, r.1)).collect() });
        }
        if fields.is_empty() {
            return None;
        }
        // Nested ranges and coincident empty fields have no single obvious editing order.
        let spans: Vec<(usize, usize)> =
            fields.iter().flat_map(|f| f.ranges.iter().copied()).collect();
        for (at, a) in spans.iter().enumerate() {
            for b in spans.iter().skip(at + 1) {
                let nested = (a.0 == a.1 && b.0 < a.0 && a.0 < b.1)
                    || (b.0 == b.1 && a.0 < b.0 && b.0 < a.1);
                let overlap = a.0 < a.1 && b.0 < b.1 && a.0 < b.1 && b.0 < a.1;
                let coincident = a == b;
                if nested || overlap || coincident {
                    return None;
                }
            }
        }
        if final_at.is_some_and(|at| spans.iter().any(|r| r.0 < r.1 && r.0 < at && at < r.1)) {
            return None;
        }
        Some(Self {
            path,
            fields,
            current: 0,
            selected: true,
            final_at,
            end: base.saturating_add(inserted),
            owns_undo: false,
        })
    }

    /// Keep the accepted completion and every placeholder edit in one undo step.
    pub(crate) fn open_undo(&mut self, doc: &mut Doc) {
        if !doc.session_open() {
            doc.begin_session();
            self.owns_undo = true;
        }
    }

    pub(crate) fn owns_undo(&self) -> bool {
        self.owns_undo
    }

    pub(super) fn path(&self) -> &std::path::Path {
        &self.path
    }

    fn finish_position(&self) -> usize {
        self.final_at.unwrap_or(self.end)
    }

    fn select_current(&self, doc: &mut Doc) {
        let (start, end) = self.fields[self.current].ranges[0];
        doc.move_caret(start, false);
        if end > start {
            doc.move_caret(end, true);
        }
    }

    fn write_current(&mut self, doc: &mut Doc, value: String) -> bool {
        let old = self.fields[self.current].ranges.clone();
        let new_len = value.len();
        let edits: Vec<(usize, usize, String)> =
            old.iter().map(|&(from, to)| (from, to, value.clone())).collect();
        let changed = doc.apply_lsp_edits(&edits);
        let mut delta = 0isize;
        let mut replaced = Vec::with_capacity(old.len());
        for &(from, to) in &old {
            let start = (from as isize + delta).max(0) as usize;
            replaced.push((start, start + new_len));
            delta += new_len as isize - (to - from) as isize;
        }
        for (index, field) in self.fields.iter_mut().enumerate() {
            if index == self.current {
                continue;
            }
            for (from, to) in &mut field.ranges {
                *from = shift_point(*from, &old, new_len);
                *to = shift_point(*to, &old, new_len);
            }
        }
        self.fields[self.current].ranges = replaced;
        self.final_at = self.final_at.map(|at| shift_point(at, &old, new_len));
        self.end = (self.end as isize + delta).max(0) as usize;
        self.selected = false;
        let (_, end) = self.fields[self.current].ranges[0];
        doc.move_caret(end, false);
        changed
    }

    pub(super) fn type_text(&mut self, doc: &mut Doc, text: &str) -> bool {
        let old = if self.selected {
            String::new()
        } else {
            let (from, to) = self.fields[self.current].ranges[0];
            doc.slice(from, to)
        };
        self.write_current(doc, format!("{old}{text}"))
    }

    pub(super) fn backspace(&mut self, doc: &mut Doc) -> bool {
        if self.selected {
            return self.write_current(doc, String::new());
        }
        let (from, to) = self.fields[self.current].ranges[0];
        if from == to {
            return false;
        }
        let mut value = doc.slice(from, to);
        value.pop();
        self.write_current(doc, value)
    }

    pub(super) fn delete(&mut self, doc: &mut Doc) -> bool {
        if self.selected { self.write_current(doc, String::new()) } else { false }
    }

    /// Move to the next field, or finish after the last one.
    pub(super) fn tab(&mut self, doc: &mut Doc, backward: bool) -> bool {
        if backward {
            if self.current > 0 {
                self.current -= 1;
                self.selected = true;
                self.select_current(doc);
            }
            return false;
        }
        if self.current + 1 < self.fields.len() {
            self.current += 1;
            self.selected = true;
            self.select_current(doc);
            return false;
        }
        doc.move_caret(self.finish_position(), false);
        true
    }
}

/// Where an old position lands after replacing some sorted, non-overlapping ranges.
fn shift_point(point: usize, ranges: &[(usize, usize)], new_len: usize) -> usize {
    let mut delta = 0isize;
    for &(from, to) in ranges {
        if from == to {
            if point >= from {
                delta += new_len as isize;
            }
        } else if point >= to {
            delta += new_len as isize - (to - from) as isize;
        }
    }
    (point as isize + delta).max(0) as usize
}

pub(crate) fn finish(app: &mut App, lsp: &mut super::LspSession) {
    let Some(session) = lsp.snippet.take() else { return };
    let active = app.active;
    if let Some(doc) = app.state.get_mut(active).and_then(|state| state.edit.editor.as_mut()) {
        doc.move_caret(session.finish_position(), false);
        if session.owns_undo {
            doc.end_session();
        }
    }
}

#[cfg(test)]
#[path = "snippet_tests.rs"]
mod tests;
