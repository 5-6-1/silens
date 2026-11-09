//! Drawing the find/replace bar: the query, the option toggles, the counter and the buttons.

use crate::*;

impl App {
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
            // ↑/↓ walk the queries already run — the muscle memory every IDE installs.
            if query.has_focus() {
                for (key, step) in [(egui::Key::ArrowUp, -1isize), (egui::Key::ArrowDown, 1)] {
                    if ui.input(|input| input.key_pressed(key))
                        && let Some((at, text)) =
                            super::find_regex::walk(&self.find.history, self.find.history_at, step)
                    {
                        self.find.history_at = Some(at);
                        self.find.query = text;
                        self.find.pending = Some(std::time::Instant::now());
                    }
                }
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
            // `.*`: treat the query as a regular expression.
            if ui.selectable_label(self.find.regex, ".*").on_hover_text("正则表达式").clicked()
            {
                self.find.regex = !self.find.regex;
                self.find.searched = (usize::MAX, String::new(), false, false, 0);
            }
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
}
