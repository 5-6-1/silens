//! The picture dialog: what a picture shows, and where its file is.
//!
//! A picture on the page is one span of the source, `![description](address)`, so changing either
//! part is one replacement of that span — the page never holds a second copy of it. The dialog is
//! drawn here and the answer is handed back, because only the host can reach the document.

use crate::i18n;
use crate::*;

/// What the picture dialog is asking: the words a reader hears, and the file they name.
#[derive(Clone, Debug, Default)]
pub(crate) struct PictureAsk {
    /// The description inside the brackets.
    pub(crate) alt: String,
    /// The address the picture is read from.
    pub(crate) url: String,
    /// The source span the answer replaces: the whole `![...](...)`, not just its words.
    pub(crate) span: std::ops::Range<usize>,
    /// When the card went up, for the same click-outside grace the link dialog needs.
    pub(crate) opened: f64,
}

#[cfg(test)]
impl super::MarkdownRender {
    /// The picture dialog open on this session, if any.
    pub(crate) fn picture_dialog(&self) -> Option<&PictureAsk> {
        self.page.picture_ask.as_ref()
    }

    /// Open or replace the picture dialog on this session.
    pub(crate) fn open_picture(&mut self, ask: PictureAsk) {
        self.page.picture_ask = Some(ask);
    }

    /// The screen rectangle of the first painted picture, for exercising its pointer hit area.
    pub(crate) fn picture_center(&self) -> Option<egui::Pos2> {
        let drawn = self.page.rects();
        drawn
            .iter()
            .find(|drawn| drawn.run.picture.is_some())
            .map(|drawn| drawn.rect.center())
    }
}

/// Draw the dialog; answer the span, the description and the address when 替换 was pressed.
///
/// The dialog lives in the page that opened it, so the shell and the context hold no copy of what
/// the reader typed, and closing the tab closes the dialog with it.
pub(crate) fn modal(
    ctx: &egui::Context, asked: &mut Option<PictureAsk>,
) -> Option<(std::ops::Range<usize>, String, String)> {
    let mut ask = asked.take()?;
    if ask.opened == 0.0 {
        ask.opened = crate::configure::input_facts::InputFacts::capture(ctx).time();
    }
    {
        let mut replace = false;
        let mut cancel = false;
        let area = egui::Area::new(egui::Id::unique("picture-modal"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(
                ctx.content_rect().center().x - 190.0,
                ctx.content_rect().center().y - 100.0,
            ));
        let response = area.show(ctx, |ui| {
            // Read the key before a single-line field can swallow it.
            let enter = crate::configure::input_facts::InputFacts::capture(ui.ctx())
                .pressed(egui::Key::Enter);
            let card = egui::Frame::new()
                .fill(theme::surface(theme::Surface::High))
                .stroke(egui::Stroke::new(1.0, theme::border()))
                .corner_radius(theme::radius_md())
                .inner_margin(10.0);
            card.show(ui, |ui| {
                ui.set_min_width(360.0);
                ui.label(egui::RichText::new(i18n::t("pic-image")).size(15.0));
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(i18n::t("pic-caption")).size(12.0).color(theme::text2()),
                );
                let alt = ui.add(
                    egui::TextEdit::singleline(&mut ask.alt)
                        .align(egui::Align2::LEFT_TOP)
                        .hint_text(i18n::t("pic-caption-hint"))
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(4.0);
                ui.label(egui::RichText::new(i18n::t("pic-url")).size(12.0).color(theme::text2()));
                let url = egui::TextEdit::singleline(&mut ask.url)
                    .align(egui::Align2::LEFT_TOP)
                    .hint_text(i18n::t("pic-url-hint"))
                    .desired_width(f32::INFINITY);
                let url = ui.add(url);
                if !alt.has_focus() && !url.has_focus() && !url.lost_focus() {
                    alt.request_focus();
                }
                if enter && !ask.url.trim().is_empty() {
                    replace = true;
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            !ask.url.trim().is_empty(),
                            egui::Button::new(i18n::t("dialog-replace")),
                        )
                        .clicked()
                    {
                        replace = true;
                    }
                    if ui.button(i18n::t("dialog-cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
        });
        if replace && !ask.url.trim().is_empty() {
            return Some((ask.span, ask.alt, ask.url));
        }
        let facts = crate::configure::input_facts::InputFacts::capture(ctx);
        let escape = facts.pressed(egui::Key::Escape);
        let now = facts.time();
        let outside = now > ask.opened + 0.1
            && facts.pointer_any_click()
            && !response.response.contains_pointer();
        if cancel || escape || outside {
            return None;
        }
        *asked = Some(ask);
        None
    }
}
