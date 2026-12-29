//! Find, replace, and jumping to a line.
use crate::i18n::{self, Val};
use crate::{App, Data};
impl App {
    /// Row 3 (optional): find / replace bar.
    pub(crate) fn selected_query(&self) -> Option<String> {
        let state = self.state.get(self.active)?;
        let doc = state.edit.editor.as_ref()?;
        let selected = doc.selected_text()?;
        let trimmed = selected.trim();
        (!trimmed.is_empty() && !trimmed.contains('\n')).then(|| trimmed.to_owned())
    }

    /// Close the bar and forget what it found.
    ///
    /// Escape used to only set `open = false`, leaving the match list (and so the bands on the
    /// text) in place; the × button cleared it. Two ways to close, two behaviours — now all of
    /// them come through here.
    pub(crate) fn close_find(&mut self) {
        self.find.open = false;
        self.find.replace_open = false;
        self.find.matches.clear();
        // The word goes with the card. Left behind, it came back on the next Ctrl+F as a query
        // nobody had typed this time, next to a counter reading 0/0 — which reads as "found
        // nothing" when it only meant "nothing searched yet". The history keeps it one ↑ away.
        self.find.query.clear();
        self.find.replace.clear();
        self.find.history_at = None;
        self.find.scan = None;
        self.find.stepped = None;
        self.find.pending = None;
        self.find.searched = (usize::MAX, String::new(), false, false, 0);
    }

    /// All matches of the current query in the active document.
    ///
    /// Cached: the find bar asks every frame, and on an 80 MB document a search costs
    /// tens of milliseconds. The cache key is everything the answer depends on.
    pub(crate) fn current_matches(&mut self) -> &[(usize, usize)] {
        // The bar is closed, so nothing matches: clearing the list when the bar closed was
        // undone by the very next frame, which simply searched again from the query still in
        // the field — and the bands stayed on the text after Escape.
        if !self.find.open {
            self.find.matches.clear();
            self.find.scan = None;
            self.find.stepped = None;
            self.find.pending = None;
            self.find.searched = (usize::MAX, String::new(), false, false, 0);
            return &self.find.matches;
        }
        // A 150 ms pause is what separates typing from a query worth running; without it
        // every keystroke scanned the file and the bar stuttered.
        if let Some(since) = self.find.pending {
            // A 150 ms pause fired while the reader was still typing a word, so each of the first
            // characters ran a search over the file — the bar stuttered on every keystroke. Half
            // a second reads as "done typing"; Enter and leaving the field search at once.
            if since.elapsed() < std::time::Duration::from_millis(500) {
                return &self.find.matches;
            }
            self.find.pending = None;
        }
        // Building the model reads the whole file. Doing that on every frame — even with an empty
        // query — is what made a 500 MB file take 1.7 s to show its first frame, read-only or not.
        if !self.find.query.is_empty() {
            self.ensure_model();
        }
        let generation = self.state.get(self.active).map_or(0, |state| state.edit.generation);
        let key =
            (self.active, self.find.query.clone(), self.find.case, self.find.deep, generation);
        // A streaming scan keeps producing hits after the key stops changing, so the cache has
        // to be refreshed while it runs — otherwise the bar shows the empty list from frame one.
        let scanning = self.find.scan.as_ref().is_some_and(|scan| !scan.is_done())
            || self.find.stepped.as_ref().is_some_and(|stepped| !stepped.is_done());
        if key != self.find.searched || scanning {
            self.find.matches = self.search_matches();
            // A query worth searching is worth remembering; the field walks it with ↑/↓.
            super::find_regex::remember(&mut self.find.history, &self.find.query);
            self.find.history_at = None;
            if self.find.whole_word {
                let hits = std::mem::take(&mut self.find.matches);
                self.find.matches = self.whole_word_hits(hits);
            }
            self.find.searched = key;
            if self.find.current >= self.find.matches.len() {
                self.find.current = 0;
            }
        }
        if std::env::var_os("SILENS_QUERY").is_some() {
            eprintln!("[find] open={} n={}", self.find.open, self.find.matches.len());
        }
        &self.find.matches
    }

    pub(crate) fn step_match(&mut self, forward: bool) {
        // Renderers with their own layout cannot use byte ranges: they get the direction
        // through this nonce and move their own active match.
        self.find_advance = (self.find_advance.0.wrapping_add(1), if forward { 1 } else { -1 });
        let (len, _) = {
            let matches = self.current_matches();
            (matches.len(), 0)
        };
        if len == 0 {
            self.find.current = 0;
            return;
        }
        self.find.current = if forward {
            (self.find.current + 1) % len
        } else {
            (self.find.current + len - 1) % len
        };
        let current = self.find.current;
        let start = {
            let matches = self.current_matches();
            matches.get(current).map_or(0, |(start, _)| *start)
        };
        if std::env::var_os("SILENS_TIMING").is_some() {
            eprintln!("[find] hits={len} at={start}");
        }
        self.reveal_byte(start);
    }

    pub(crate) fn replace_current(&mut self) {
        let replacement = self.find.replace.clone();
        let query = self.find.query.clone();
        let case = self.find.case;
        let current = self.find.current;
        let index = self.active;
        // A roped document owns the text; replacing the loaded window would lose the
        // change the moment the view is rebuilt.
        if let Some(doc) = self.state.get_mut(index).and_then(|state| state.edit.editor.as_mut()) {
            let Some((start, end)) = doc.find(&query, case).get(current).copied() else {
                return;
            };
            let (from, to) = (doc.char_of_byte(start), doc.char_of_byte(end));
            let _ = doc.commit_current(&[crate::app::doc::TextEdit::new(
                from,
                to,
                replacement.as_str(),
            )]);
            let left = doc.find(&query, case).len();
            if let Some(state) = self.state.get_mut(index) {
                state.edit.dirty = true;
            }
            self.notice_info(i18n::tf("replace-one-left", &[("left", Val::Num(left as f64))]));
        }
    }

    pub(crate) fn replace_all(&mut self) {
        let replacement = self.find.replace.clone();
        let query = self.find.query.clone();
        let case = self.find.case;
        let index = self.active;
        // The model may hold the whole file; replacing the window would lose it.
        if let Some(model) = self.state.get_mut(index).and_then(|state| state.edit.editor.as_mut())
        {
            let hits = model.find(&query, case);
            if hits.is_empty() {
                return;
            }
            let count = hits.len();
            // One edit, not one per hit. Each `replace_range` costs time in proportion to the
            // document, so twenty thousand of them took minutes and gigabytes; splicing the new
            // text here and writing it once is linear, and it is also the single undo step the
            // reader means by "undo the replace all".
            let whole = model.text().to_string();
            let rebuilt = spliced(&whole, &hits, &replacement);
            let len = model.len();
            let _ = model.commit_current(&[crate::app::doc::TextEdit::new(0, len, rebuilt)]);
            if let Some(state) = self.state.get_mut(index) {
                state.edit.dirty = true;
            }
            self.notice_info(i18n::tf("replace-count", &[("count", Val::Num(count as f64))]));
            return;
        }
        let Some(doc) = self.tabs.get_mut(index) else {
            return;
        };
        let Data::Text(text) = doc.data_mut() else {
            return;
        };
        let matches = find_matches(&text.text, &query, case);
        if matches.is_empty() {
            return;
        }
        let count = matches.len();
        let mut result = String::with_capacity(text.text.len());
        let mut last = 0;
        for (start, end) in &matches {
            result.push_str(&text.text[last..*start]);
            result.push_str(&replacement);
            last = *end;
        }
        result.push_str(&text.text[last..]);
        text.text = result;
        text.rebuild_lines();
        if let Some(state) = self.state.get_mut(self.active) {
            state.edit.dirty = true;
        }
        self.notice_info(i18n::tf("replace-all-done", &[("count", Val::Num(count as f64))]));
    }

    pub(crate) fn jump_to_line(&mut self, line: usize) {
        // The model knows the whole file — a rope, or a mapping with its index. Asking the
        // loaded window instead is why "go to line 1 000 000" did nothing on a big file.
        if let Some((byte, lines)) = self.line_byte(line) {
            if line > lines {
                self.notice_info(i18n::tf("find-file-lines", &[("lines", Val::Num(lines as f64))]));
            }
            self.reveal_byte(byte);
            return;
        }
        if let Some(byte) = self.window_byte(line) {
            self.reveal_byte(byte);
        }
    }

    /// Put the editor caret on a byte range; the editor picks it up next frame.
    /// Bring a byte offset into view by scrolling the tab. Setting the caret
    /// through `TextEditState` does not survive the widget's own bookkeeping,
    /// whereas the scroll offset is plain state we own.
    pub(crate) fn reveal_byte(&mut self, start: usize) {
        // A roped document knows the whole file, so the caret can simply move there
        // and the viewer's keep-visible rule brings it on screen.
        let index = self.active;
        if let Some(doc) = self.state.get_mut(index).and_then(|state| state.edit.editor.as_mut()) {
            let caret = doc.char_of_byte(start);
            doc.move_caret(caret, false);
            if let Some(state) = self.state.get_mut(index) {
                state.view.edit_pending = true;
                // The drawn cursor is the helix selection, not the buffer's caret, so moving the
                // buffer alone left the page on line 1 while the status said otherwise. Handing
                // the byte to the body is what moves both: it writes the selection and scrolls.
                state.view.reveal = Some(start);
            }
            return;
        }
        self.ensure_byte_in_window(start as u64);
        let (line, line_height) = {
            let Some(doc) = self.tabs.get(self.active) else {
                return;
            };
            let Data::Text(text) = doc.data() else {
                return;
            };
            let line =
                text.line_starts.partition_point(|offset| *offset <= start).saturating_sub(1);
            // egui rows sit slightly above 1.25x the font size; using the real
            // metric keeps "goto line" landing on the requested row.
            let measured = self.state.get(self.active).map_or(0.0, |state| state.view.row_height);
            let height = if measured > 1.0 { measured } else { self.body_size() * 1.25 };
            (line, height)
        };
        if let Some(state) = self.state.get_mut(self.active) {
            if line_height > 1.0 {
                let offset = (line as f32 * line_height - 120.0).max(0.0);
                state.view.edit_offset = offset;
                state.view.render_offset = offset;
                state.view.edit_pending = true;
                state.view.render_pending = true;
                state.view.reveal = None;
            } else {
                // Not measured yet: retry once the editor has drawn a frame.
                state.view.reveal = Some(start);
            }
        }
    }
}
/// Byte ranges of every occurrence of `query` (ASCII case-folding when `case` is
/// off). Byte offsets stay on character boundaries because both sides are UTF-8.
pub(crate) fn find_matches(text: &str, query: &str, case: bool) -> Vec<(usize, usize)> {
    if query.is_empty() {
        return Vec::new();
    }
    let haystack = text.as_bytes();
    let needle = query.as_bytes();
    if needle.len() > haystack.len() {
        return Vec::new();
    }

    let mut out = Vec::new();
    let mut index = 0;
    while index + needle.len() <= haystack.len() {
        let window = &haystack[index..index + needle.len()];
        let hit = if case { window == needle } else { window.eq_ignore_ascii_case(needle) };
        if hit {
            out.push((index, index + needle.len()));
            index += needle.len();
        } else {
            index += 1;
        }
    }
    out
}
impl App {
    /// The find switches, as the folder search wants them.
    ///
    /// One source: the find bar owns the three boxes, and anything else that matches text asks
    /// here instead of keeping its own copy.
    pub(crate) fn find_options(&self) -> super::matcher::Options {
        super::matcher::Options {
            case: self.find.case,
            regex: self.find.regex,
            whole: self.find.whole_word,
        }
    }
}

impl crate::FindState {
    /// `SILENS_QUERY=<text>`: open the bar already holding this query.
    pub(crate) fn with_probe_query() -> Self {
        let mut find = Self::default();
        if let Some(query) = std::env::var_os("SILENS_QUERY") {
            find.open = true;
            find.query = query.to_string_lossy().into_owned();
            find.pending = Some(std::time::Instant::now());
        }
        find
    }
}

/// `text` with every hit in `hits` (byte ranges, ascending) swapped for `replacement`.
pub(crate) fn spliced(text: &str, hits: &[(usize, usize)], replacement: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for (start, end) in hits {
        out.push_str(&text[last..*start]);
        out.push_str(replacement);
        last = *end;
    }
    out.push_str(&text[last..]);
    out
}

#[cfg(test)]
#[path = "find_replace_tests.rs"]
mod find_replace_tests;
