//! The find/replace card: a small floating card at the top right of the page.
//!
//! It used to be a full-width strip that pushed the text down. A strip costs a row of the page
//! forever, and a query box 340 points wide for a filename is mostly empty; this is a card that
//! can be dragged away, that shows the replacement only when the reader asked for it, and that
//! starts narrow enough to read at a glance. Ctrl+F opens it with the query alone, Ctrl+H with
//! the replacement showing.

use crate::i18n::Val;
use crate::*;

/// Height of one row of the card.
const ROW: f32 = 26.0;
/// How wide the two fields are: half of what a full-width strip gave them, which was already
/// more than a query ever needs.
const FIELD_W: f32 = 180.0;

impl App {
    /// Draw the card, if it is open, in the top right of `body`.
    pub(crate) fn find_bar(&mut self, ctx: &egui::Context, body: egui::Rect) {
        // A pending search must produce a frame, or it waits for the next keystroke.
        if self.find.pending.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(160));
        }
        if !self.find.open || self.active_is_dir() {
            return;
        }

        // A browser cannot report byte offsets; it highlights on its own.
        let total = if self.browser_find { 0 } else { self.current_matches().len() };
        if self.find.current >= total {
            self.find.current = 0;
        }
        let counter = if self.browser_find {
            i18n::t("find-browser")
        } else if total == 0 {
            "0/0".to_owned()
        } else {
            // While a mapping is scanned the count is still growing; saying so on the counter is
            // where a reader looks, not in the status bar at the other end.
            match self.find.scan.as_ref().filter(|scan| !scan.is_done()) {
                Some(scan) => {
                    let (scanned, bytes) = scan.progress();
                    let percent = (scanned * 100).checked_div(bytes).unwrap_or(100);
                    i18n::tf(
                        "find-count",
                        &[
                            ("at", Val::Num((self.find.current + 1) as f64)),
                            ("total", Val::Num(total as f64)),
                            ("percent", Val::Num(percent as f64)),
                        ],
                    )
                }
                None => format!("{}/{}", self.find.current + 1, total),
            }
        };

        let mut action = 0u8;
        let mut toggle_replace = false;
        // The card floats over the page's top right corner and stays where a reader put it: it is
        // a layer, not a row, so the page underneath keeps its full height and its first line.
        let card = egui::Area::new(egui::Id::unique("find-card"))
            .order(egui::Order::Foreground)
            .pivot(egui::Align2::RIGHT_TOP)
            .default_pos(body.right_top() + egui::vec2(-12.0, 8.0))
            .movable(true);
        card.constrain(true).show(ctx, |ui| {
            let frame = theme::floating().inner_margin(egui::Margin::symmetric(8, 6));
            frame.show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(4.0, 3.0);
                ui.horizontal(|ui| {
                    let open = self.find.replace_open;
                    let arrow = if open { "▾" } else { "▸" };
                    if ui
                        .add_sized([18.0, ROW], egui::Button::new(arrow).frame(false))
                        .on_hover_text(if open {
                            i18n::t("find-collapse")
                        } else {
                            i18n::t("find-expand")
                        })
                        .clicked()
                    {
                        toggle_replace = true;
                    }
                    let query = ui.add_sized(
                        [FIELD_W, ROW],
                        egui::TextEdit::singleline(&mut self.find.query)
                            .align(egui::Align2::LEFT_TOP)
                            .frame(theme::field())
                            .id(egui::Id::unique("find-query"))
                            .hint_text(i18n::t("find-what")),
                    );
                    if self.find.focus_query {
                        query.request_focus();
                        self.find.focus_query = false;
                    }
                    let facts = crate::configure::input_facts::InputFacts::capture(ui.ctx());
                    // ↑/↓ walk the queries already run — the muscle memory every editor
                    // installs.
                    if query.has_focus() {
                        for (key, step) in
                            [(egui::Key::ArrowUp, -1isize), (egui::Key::ArrowDown, 1)]
                        {
                            if facts.pressed(key)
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
                    if query.has_focus() && facts.pressed(egui::Key::Enter) {
                        // Enter means "look everywhere", not just the first few MB.
                        self.find.deep = true;
                        self.find.current = 0;
                        self.step_match(true);
                    }
                    ui.add_sized(
                        [52.0, ROW],
                        egui::Label::new(
                            egui::RichText::new(counter).size(11.5).color(theme::text3()),
                        ),
                    );
                    // The options cost a click each, so they live behind one of them.
                    // The four icons carry the theme's second text colour: the frame-less
                    // button took egui's widget grey, which on a dark card was the card.
                    ui.menu_button(
                        egui::RichText::new("⋯").size(13.0).color(theme::text2()),
                        |ui| {
                            self.find_option_menu(ui);
                        },
                    );
                    if ui
                        .add_sized(
                            [24.0, ROW],
                            egui::Button::new(egui::RichText::new("↑").color(theme::text2()))
                                .frame(false),
                        )
                        .on_hover_text(i18n::t("find-previous"))
                        .clicked()
                    {
                        action = 2;
                    }
                    if ui
                        .add_sized(
                            [24.0, ROW],
                            egui::Button::new(egui::RichText::new("↓").color(theme::text2()))
                                .frame(false),
                        )
                        .on_hover_text(i18n::t("find-next"))
                        .clicked()
                    {
                        action = 1;
                    }
                    if ui
                        .add_sized(
                            [24.0, ROW],
                            egui::Button::new(egui::RichText::new("×").color(theme::text2()))
                                .frame(false),
                        )
                        .on_hover_text(i18n::t("find-close"))
                        .clicked()
                    {
                        action = 5;
                    }
                });
                if self.find.replace_open {
                    ui.horizontal(|ui| {
                        // Line the field up under the query: the chevron and its gap.
                        ui.add_space(18.0 + 4.0);
                        ui.add_sized(
                            [FIELD_W, ROW],
                            egui::TextEdit::singleline(&mut self.find.replace)
                                .align(egui::Align2::LEFT_TOP)
                                .frame(theme::field())
                                .hint_text(i18n::t("find-with")),
                        );
                        if ui
                            .add_sized([48.0, ROW], egui::Button::new(i18n::t("find-replace")))
                            .clicked()
                        {
                            action = 3;
                        }
                        if ui
                            .add_sized([76.0, ROW], egui::Button::new(i18n::t("find-replace-all")))
                            .clicked()
                        {
                            action = 4;
                        }
                    });
                }
            });
        });

        if toggle_replace {
            self.find.replace_open = !self.find.replace_open;
        }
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
            .selectable_label(self.find.regex, i18n::t("find-regex"))
            .on_hover_text(i18n::t("find-regex-hint"))
            .clicked()
        {
            self.find.regex = !self.find.regex;
            stale = true;
        }
        if ui.selectable_label(self.find.whole_word, i18n::t("find-whole-word")).clicked() {
            self.find.whole_word = !self.find.whole_word;
            stale = true;
        }
        if ui.selectable_label(self.find.case, i18n::t("find-case")).clicked() {
            self.find.case = !self.find.case;
        }
        if stale {
            // Invalidate the cache so the next frame re-filters.
            self.find.searched = (usize::MAX, String::new(), false, false, 0);
        }
    }
}
