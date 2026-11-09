//! Find, replace, and jumping to a line.
use crate::{App, Data, theme};
impl App {
    /// Row 3 (optional): find / replace bar.
    pub(crate) fn find_bar(&mut self, ui: &mut egui::Ui) {
        // A pending search must produce a frame, or it waits for the next keystroke.
        if self.find.pending.is_some() {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(160));
        }
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, 0.0, theme::chrome());

        // A browser cannot report byte offsets; it highlights on its own.
        let total = if self.browser_find { 0 } else { self.current_matches().len() };
        if self.find.current >= total {
            self.find.current = 0;
        }

        let mut action = 0u8;
        ui.horizontal_centered(|ui| {
            ui.add_space(8.0);
            ui.label(egui::RichText::new("查找").size(12.0).color(theme::text2()));
            let query = ui.add(
                egui::TextEdit::singleline(&mut self.find.query)
                    .frame(theme::field())
                    .id(egui::Id::unique("find-query"))
                    .desired_width(220.0)
                    .hint_text("查找内容"),
            );
            if self.find.focus_query {
                query.request_focus();
                self.find.focus_query = false;
            }
            if query.lost_focus() && self.find.pending.is_some() {
                self.find.pending = None;
            }
            if query.changed() {
                self.find.deep = false;
                // Do not search on every keystroke: one search per pause.
                self.find.pending = Some(std::time::Instant::now());
            }
            if query.has_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                // Enter means "look everywhere", not just the first few MB.
                self.find.deep = true;
                self.find.current = 0;
                self.step_match(true);
            }
            query.changed();
            // `全词`: only matches that stand alone — the option every editor's find has.
            if ui
                .selectable_label(self.find.whole_word, "全词")
                .on_hover_text("只匹配整词")
                .clicked()
            {
                self.find.whole_word = !self.find.whole_word;
                // Invalidate the cache so the next frame re-filters.
                self.find.searched = (usize::MAX, String::new(), false, false, 0);
            }
            if ui.selectable_label(self.find.case, "Aa").on_hover_text("区分大小写").clicked()
            {
                self.find.case = !self.find.case;
            }
            let counter = if self.browser_find {
                "浏览器查找".to_owned()
            } else if total == 0 {
                "0/0".to_owned()
            } else {
                // While a mapping is scanned the count is still growing; saying so on the
                // counter is where a reader looks, not in the status bar at the other end.
                match self.find.scan.as_ref().filter(|scan| !scan.is_done()) {
                    Some(scan) => {
                        let (scanned, bytes) = scan.progress();
                        let percent = (scanned * 100).checked_div(bytes).unwrap_or(100);
                        format!("{}/{} · {percent}%", self.find.current + 1, total)
                    }
                    None => format!("{}/{}", self.find.current + 1, total),
                }
            };
            ui.label(egui::RichText::new(counter).size(11.5).color(theme::text3()));
            if ui.button("↑").on_hover_text("上一个").clicked() {
                action = 2;
            }
            if ui.button("↓").on_hover_text("下一个").clicked() {
                action = 1;
            }
            ui.add_space(10.0);
            ui.label(egui::RichText::new("替换").size(12.0).color(theme::text2()));
            ui.add(
                egui::TextEdit::singleline(&mut self.find.replace)
                    .frame(theme::field())
                    .desired_width(200.0)
                    .hint_text("替换为"),
            );
            if ui.button("替换").clicked() {
                action = 3;
            }
            if ui.button("全部替换").clicked() {
                action = 4;
            }
            if ui.button("×").clicked() {
                action = 5;
            }
        });

        match action {
            1 => self.step_match(true),
            2 => self.step_match(false),
            3 => self.replace_current(),
            4 => self.replace_all(),
            5 => {
                self.find.open = false;
                // The underlay is drawn from these hits: leaving them behind paints
                // highlights for a search the reader has already closed.
                self.find.matches.clear();
                self.find.searched = (usize::MAX, String::new(), false, false, 0);
            }
            _ => {}
        }
    }

    /// The selected text, when it is a single line worth searching for.
    pub(crate) fn selected_query(&self) -> Option<String> {
        let state = self.state.get(self.active)?;
        let doc = state.editor.as_ref()?;
        let selected = doc.selected_text()?;
        let trimmed = selected.trim();
        (!trimmed.is_empty() && !trimmed.contains('\n')).then(|| trimmed.to_owned())
    }

    /// All matches of the current query in the active document.
    ///
    /// Cached: the find bar asks every frame, and on an 80 MB document a search costs
    /// tens of milliseconds. The cache key is everything the answer depends on.
    pub(crate) fn current_matches(&mut self) -> &[(usize, usize)] {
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
        let generation = self.state.get(self.active).map_or(0, |state| state.generation);
        let key =
            (self.active, self.find.query.clone(), self.find.case, self.find.deep, generation);
        // A streaming scan keeps producing hits after the key stops changing, so the cache has
        // to be refreshed while it runs — otherwise the bar shows the empty list from frame one.
        let scanning = self.find.scan.as_ref().is_some_and(|scan| !scan.is_done())
            || self.find.stepped.as_ref().is_some_and(|stepped| !stepped.is_done());
        if key != self.find.searched || scanning {
            self.find.matches = self.search_matches();
            if self.find.whole_word {
                let hits = std::mem::take(&mut self.find.matches);
                self.find.matches = self.whole_word_hits(hits);
            }
            self.find.searched = key;
            if self.find.current >= self.find.matches.len() {
                self.find.current = 0;
            }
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
        if std::env::var_os("JUST_OPEN_TIMING").is_some() {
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
        if let Some(doc) = self.state.get_mut(index).and_then(|state| state.editor.as_mut()) {
            let Some((start, end)) = doc.find(&query, case).get(current).copied() else {
                return;
            };
            let (from, to) = (doc.char_of_byte(start), doc.char_of_byte(end));
            doc.replace_range(from, to, &replacement);
            let left = doc.find(&query, case).len();
            if let Some(state) = self.state.get_mut(index) {
                state.dirty = true;
            }
            self.hint = Some(format!("已替换 1 处 · 剩余 {left}"));
        }
    }

    pub(crate) fn replace_all(&mut self) {
        let replacement = self.find.replace.clone();
        let query = self.find.query.clone();
        let case = self.find.case;
        let index = self.active;
        // The model may hold the whole file; replacing the window would lose it.
        if let Some(model) = self.state.get_mut(index).and_then(|state| state.editor.as_mut()) {
            let hits = model.find(&query, case);
            if hits.is_empty() {
                return;
            }
            let count = hits.len();
            // Back to front, so earlier offsets stay valid.
            for (start, end) in hits.iter().rev() {
                let (from, to) = (model.char_of_byte(*start), model.char_of_byte(*end));
                model.replace_range(from, to, &replacement);
            }
            if let Some(state) = self.state.get_mut(index) {
                state.dirty = true;
            }
            self.hint = Some(format!("已替换 {count} 处"));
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
            state.dirty = true;
        }
        self.hint = Some(format!("已全部替换 {count} 处"));
    }

    pub(crate) fn jump_to_line(&mut self, line: usize) {
        // The model knows the whole file — a rope, or a mapping with its index. Asking the
        // loaded window instead is why "go to line 1 000 000" did nothing on a big file.
        if let Some((byte, lines)) = self.line_byte(line) {
            if line > lines {
                self.hint = Some(format!("文件只有 {lines} 行"));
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
        if let Some(doc) = self.state.get_mut(index).and_then(|state| state.editor.as_mut()) {
            let caret = doc.char_of_byte(start);
            doc.move_caret(caret, false);
            if let Some(state) = self.state.get_mut(index) {
                state.edit_pending = true;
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
            let measured = self.state.get(self.active).map_or(0.0, |state| state.row_height);
            let height = if measured > 1.0 { measured } else { self.body_size() * 1.25 };
            (line, height)
        };
        if let Some(state) = self.state.get_mut(self.active) {
            if line_height > 1.0 {
                let offset = (line as f32 * line_height - 120.0).max(0.0);
                state.edit_offset = offset;
                state.render_offset = offset;
                state.edit_pending = true;
                state.render_pending = true;
                state.reveal = None;
            } else {
                // Not measured yet: retry once the editor has drawn a frame.
                state.reveal = Some(start);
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
