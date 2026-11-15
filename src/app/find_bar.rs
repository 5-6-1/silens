//! Drawing the find/replace card: the query on top, the replacement under it.
//!
//! Two rows in a card, the way every text tool since Notepads draws it: the thing you type most
//! gets the width, the buttons sit at the right edge, and the options that cost a click hide
//! behind one `⋯` instead of five toggle labels nobody reads twice.

use crate::*;

/// Margin inside the strip around the card.
const PAD: f32 = 8.0;
/// Height of one row of the card.
const ROW: f32 = 26.0;
/// The card is this wide, unless the window is narrower.
const CARD_W: f32 = 560.0;
/// Everything the card needs: two rows, three gaps and the strip margins.
pub(crate) const CARD_H: f32 = ROW * 2.0 + 6.0 * 3.0;

impl App {
    pub(crate) fn find_bar(&mut self, ui: &mut egui::Ui) {
        // A pending search must produce a frame, or it waits for the next keystroke.
        if self.find.pending.is_some() {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(160));
        }
        let strip = ui.max_rect();
        ui.painter().rect_filled(strip, 0.0, theme::chrome());

        // A browser cannot report byte offsets; it highlights on its own.
        let total = if self.browser_find { 0 } else { self.current_matches().len() };
        if self.find.current >= total {
            self.find.current = 0;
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

        let width = CARD_W.min((strip.width() - 2.0 * PAD).max(240.0));
        let card = egui::Rect::from_min_size(
            egui::pos2(strip.right() - PAD - width, strip.top() + PAD),
            egui::vec2(width, CARD_H),
        );
        ui.painter().rect_filled(card, theme::radius_md(), theme::card());
        ui.painter().rect_stroke(
            card,
            theme::radius_md(),
            egui::Stroke::new(1.0, theme::border()),
            egui::StrokeKind::Inside,
        );

        let mut action = 0u8;
        let inner = card.shrink2(egui::vec2(8.0, 6.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(4.0, 3.0);
            ui.horizontal(|ui| {
                // Everything to the right of the field: counter, the `⋯` menu, three icon
                // buttons and the gaps between them. Too small and the `×` is clipped.
                let used = 200.0;
                let query = ui.add_sized(
                    [(inner.width() - used).max(80.0), ROW],
                    egui::TextEdit::singleline(&mut self.find.query)
                        .frame(theme::field())
                        .id(egui::Id::unique("find-query"))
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
                            && let Some((at, text)) = super::find_regex::walk(
                                &self.find.history,
                                self.find.history_at,
                                step,
                            )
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
                ui.add_sized(
                    [54.0, ROW],
                    egui::Label::new(egui::RichText::new(counter).size(11.5).color(theme::text3())),
                );
                // The options cost a click each, so they live behind one of them.
                ui.menu_button(egui::RichText::new("⋯").size(13.0), |ui| {
                    self.find_option_menu(ui);
                });
                if ui
                    .add_sized([24.0, ROW], egui::Button::new("↑").frame(false))
                    .on_hover_text("上一个")
                    .clicked()
                {
                    action = 2;
                }
                if ui
                    .add_sized([24.0, ROW], egui::Button::new("↓").frame(false))
                    .on_hover_text("下一个")
                    .clicked()
                {
                    action = 1;
                }
                if ui
                    .add_sized([24.0, ROW], egui::Button::new("×").frame(false))
                    .on_hover_text("关闭")
                    .clicked()
                {
                    action = 5;
                }
            });
            ui.horizontal(|ui| {
                let used = 48.0 + 76.0;
                ui.add_sized(
                    [(inner.width() - used).max(80.0), ROW],
                    egui::TextEdit::singleline(&mut self.find.replace)
                        .frame(theme::field())
                        .hint_text("替换为"),
                );
                if ui.add_sized([48.0, ROW], egui::Button::new("替换")).clicked() {
                    action = 3;
                }
                if ui.add_sized([76.0, ROW], egui::Button::new("全部替换")).clicked() {
                    action = 4;
                }
            });
        });

        match action {
            1 => self.step_match(true),
            2 => self.step_match(false),
            3 => self.replace_current(),
            4 => self.replace_all(),
            5 => self.close_find(),
            _ => {}
        }
    }

    /// The find options, one row each: the three toggles every editor keeps here.
    fn find_option_menu(&mut self, ui: &mut egui::Ui) {
        ui.set_width(150.0);
        let mut stale = false;
        if ui
            .selectable_label(self.find.regex, "正则表达式")
            .on_hover_text("把查找内容当作 .* 表达式")
            .clicked()
        {
            self.find.regex = !self.find.regex;
            stale = true;
        }
        if ui.selectable_label(self.find.whole_word, "只匹配整词").clicked() {
            self.find.whole_word = !self.find.whole_word;
            stale = true;
        }
        if ui.selectable_label(self.find.case, "区分大小写").clicked() {
            self.find.case = !self.find.case;
        }
        if stale {
            // Invalidate the cache so the next frame re-filters.
            self.find.searched = (usize::MAX, String::new(), false, false, 0);
        }
    }
}
