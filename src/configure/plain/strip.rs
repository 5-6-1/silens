//! The bottom strip: position, the message of the moment, the file's facts and three pills
//! (line endings, encoding, and configuration). The status facts and actions live in
//! `app::ui::tabs::status`.
//!
//! Split from the frame so that a message about a save no longer has to share a slot with the
//! line and column: the reader who is watching a position keeps it while the note is up.

use crate::i18n::{self, Val};
use crate::{App, configure, theme};

/// The encodings the strip offers: the answers [`crate::encoding::decode`] can give, in the order
/// a reader would try them. "UTF-8 有损" is absent on purpose — it reports that the bytes never
/// decoded cleanly, which is a finding, not a choice.
const ENCODINGS: [&str; 5] = ["UTF-8", "UTF-8 BOM", "UTF-16 LE", "UTF-16 BE", "GBK"];

/// The two bars' own paint: the readout keeps the chrome shade, the prompt row takes the paper
/// shade with a hairline at each edge. `prompt` is absent outside helix mode, where nothing is ever
/// typed on that row.
pub(crate) fn paint_bars(painter: &egui::Painter, status: egui::Rect, prompt: Option<egui::Rect>) {
    painter.rect_filled(status, 0.0, theme::band());
    painter.hline(status.x_range(), status.top(), egui::Stroke::new(1.0, theme::border()));
    let Some(prompt) = prompt else {
        return;
    };
    painter.rect_filled(prompt, 0.0, theme::surface(theme::Surface::Low));
    for y in [prompt.top(), prompt.bottom()] {
        painter.hline(prompt.x_range(), y, egui::Stroke::new(1.0, theme::border()));
    }
}

impl App {
    pub(crate) fn status_strip(&mut self, ctx: &egui::Context, status: egui::Rect) {
        let (left_text, message, right_text) = self.status_text();
        let mut status_ui = egui::Ui::new(
            ctx.clone(),
            egui::Id::unique("status"),
            egui::UiBuilder::new()
                .max_rect(status.shrink2(egui::vec2(10.0, 0.0)))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        status_ui.set_clip_rect(status);
        let colour = match self.notice_level() {
            Some(crate::app::notice::Level::Error) => theme::error(),
            _ => theme::text3(),
        };
        // A message disappears on its own, so the frame has to come back for that to happen.
        if self.notice.is_some() {
            let life = self.notice_life();
            let left = life.saturating_sub(self.notice_at.elapsed());
            if !left.is_zero() {
                ctx.request_repaint_after(left);
            }
        }
        if self.active_load().is_some() {
            self.load_spinner(&mut status_ui);
            status_ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
        }
        // The position is the one thing a reader looks for while typing, so it is a step brighter
        // than the facts on the right: with both at `text3` the strip had no hierarchy left.
        status_ui.label(egui::RichText::new(left_text).size(11.5).color(theme::text2()));
        // A mode the reader cannot see is a trap: in Helix, typing does not type, and the only
        // honest place to say why is beside the caret's position.
        // The code names the mode that owns the keyboard, so it follows the same gate the keys
        // do: a rendered page has no Helix mode even when the setting is on.
        if crate::app::helix_run::enabled(ctx) {
            let mode = crate::app::helix_run::current_mode(ctx);
            // hx spells the three modes in three characters at the far left of its status line;
            // the Chinese name rides along in the hover text, where it costs no width.
            let (code, name) = match mode {
                crate::app::helix::Mode::Normal => ("NOR", i18n::t("strip-mode-normal")),
                crate::app::helix::Mode::Select => ("SEL", i18n::t("strip-mode-extend")),
                crate::app::helix::Mode::Insert => ("INS", i18n::t("strip-mode-insert")),
            };
            status_ui
                .label(egui::RichText::new(code).size(10.5).color(theme::accent()))
                .on_hover_text(i18n::tf("strip-mode-hint", &[("name", Val::Str(name.to_owned()))]));
        }
        // The message keeps its own slot, so the position beside it stays readable.
        // It is truncated rather than wrapped: a save prints the whole path, and a path longer
        // than the strip used to push the line and column off the end of the row.
        if let Some(message) = message {
            let said = message.to_owned();
            status_ui
                .add(
                    egui::Label::new(egui::RichText::new(message).size(11.5).color(colour))
                        .truncate(),
                )
                .on_hover_text(said);
        }
        // The buffer: the count and the prefix key a command is still waiting for. It sits in the
        // middle of the bar, between the position on the left and the facts on the right, because
        // a reader typing `3w` looks at the bar while both hands are on the keys.
        // Whether the mode is on is the configuration's answer, published once per frame; the
        // strip reads that and never the setting, or it would name a mode the body is not in.
        if crate::app::helix_run::enabled(ctx)
            && let Some(pending) = crate::app::helix_gate::prompt_pending(ctx)
        {
            status_ui.painter().text(
                status.center(),
                egui::Align2::CENTER_CENTER,
                pending,
                egui::FontId::proportional(12.0),
                theme::accent(),
            );
        }
        status_ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // Only a text tab has a line ending to switch; on a picture or a zip the pill said
            // `LF` about a file with no lines at all.
            if self.active_has_text() {
                let eol_label = if self.active_uses_crlf() { "CRLF" } else { "LF" };
                // A menu, not a toggle: flipping to "the other one" cannot say which of the two
                // the reader means, and a file may need the same style it already has.
                ui.menu_button(egui::RichText::new(eol_label).size(10.5), |ui| {
                    if ui.button(i18n::t("strip-eol-crlf")).clicked() {
                        self.set_line_endings(true);
                        ui.close();
                    }
                    if ui.button(i18n::t("strip-eol-lf")).clicked() {
                        self.set_line_endings(false);
                        ui.close();
                    }
                })
                .response
                .on_hover_text(i18n::t("strip-eol-hint"));
            }
            // The encoding is the other half of "how the bytes are read". Same shape as the
            // line-ending pill, but the list is the detector's own answers: naming one is how a
            // reader overrules a wrong guess instead of deleting the replacement characters.
            if let Some(label) = self.active_encoding_label() {
                // `label_of` is what turns the two states the detector reports ("二进制",
                // "UTF-8 有损") into words; a codec name passes through untouched.
                let shown = crate::app::ui::status_place::label_of(label);
                ui.menu_button(egui::RichText::new(shown).size(10.5), |ui| {
                    for option in ENCODINGS {
                        if ui.selectable_label(option == label, option).clicked() {
                            self.set_encoding(option);
                            ui.close();
                        }
                    }
                })
                .response
                .on_hover_text(i18n::t("strip-encoding-hint"));
            }
            // The pill names the configuration in force and lists the ones this tab may switch
            // to. It used to cycle blindly, which is a guess: a reader who wants JSON wants JSON,
            // not "the next one after Markdown". With a single candidate it would only say what
            // the reader already sees, so it is not drawn at all.
            let choices = self.config_choices();
            if choices.len() > 1 {
                let current = self.resolved_config();
                let config_name = crate::configure::display_name(configure(current).name());
                ui.menu_button(egui::RichText::new(&config_name).size(10.5), |ui| {
                    for index in choices {
                        let label = crate::configure::display_name(configure(index).name());
                        if ui.selectable_label(index == current, label).clicked() {
                            self.choose_config(index);
                            ui.close();
                        }
                    }
                })
                .response
                .on_hover_text(i18n::t("strip-config-hint"));
            }
            ui.label(egui::RichText::new(right_text).size(11.5).color(theme::text3()));
            crate::lsp::ui::status_chip(self, ui);
            // hx counts the selections on its status line, and `C` can make that more than one.
            // Its own spelling (`helix-term/src/ui/statusline.rs::render_selections`): `1 sel`
            // while there is one, else `2/3 sels` — the primary's place first, the total second.
            if crate::app::helix_run::enabled(ctx) {
                let (primary, total) = crate::app::helix_run::selection_positions(ctx);
                let text =
                    if total == 1 { "1 sel".to_owned() } else { format!("{primary}/{total} sels") };
                ui.label(egui::RichText::new(text).size(10.5).color(theme::text3()));
            }
        });
    }
}
