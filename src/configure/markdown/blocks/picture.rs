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

fn ask_id() -> egui::Id {
    egui::Id::unique("markdown/picture-ask")
}

/// Whether the page owes a projection the reader asked for outside a command.
///
/// The dialog writes through the host, which is not a command, so nothing would tell the page to
/// lay its blocks out again; this is that telling, drained by the next frame.
fn refresh_id() -> egui::Id {
    egui::Id::unique("markdown/picture-refresh")
}

/// Ask for a new projection on the next frame.
pub(crate) fn set_refresh(ctx: &egui::Context) {
    ctx.data_mut(|data| data.insert_temp(refresh_id(), true));
}

/// Take that request, if one is waiting.
pub(crate) fn take_refresh(ctx: &egui::Context) -> bool {
    ctx.data_mut(|data| data.remove_temp::<bool>(refresh_id()).unwrap_or(false))
}

/// What the reader is being asked, if the dialog is open.
pub(crate) fn ask(ctx: &egui::Context) -> Option<PictureAsk> {
    ctx.data(|data| data.get_temp::<PictureAsk>(ask_id()))
}

/// Open, update, or (`None`) close the dialog.
pub(crate) fn set_ask(ctx: &egui::Context, ask: Option<PictureAsk>) {
    if let Some(mut ask) = ask {
        if ask.opened == 0.0 {
            ask.opened = ctx.input(|input| input.time);
        }
        ctx.data_mut(|data| data.insert_temp::<PictureAsk>(ask_id(), ask));
    } else {
        ctx.data_mut(|data| data.remove_temp::<PictureAsk>(ask_id()));
    }
}

/// Draw the dialog; answer the span, the description and the address when 替换 was pressed.
pub(crate) fn modal(ctx: &egui::Context) -> Option<(std::ops::Range<usize>, String, String)> {
    App::picture_modal(ctx)
}

impl App {
    /// The picture card, drawn the way the link card is: a foreground area, not a modal layer,
    /// because a modal layer does not take the focus the fields hand out.
    pub(crate) fn picture_modal(
        ctx: &egui::Context,
    ) -> Option<(std::ops::Range<usize>, String, String)> {
        let mut ask = ask(ctx)?;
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
            let enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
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
            set_ask(ctx, None);
            return Some((ask.span, ask.alt, ask.url));
        }
        let escape = ctx.input(|input| input.key_pressed(egui::Key::Escape));
        let now = ctx.input(|input| input.time);
        let outside = now > ask.opened + 0.1
            && ctx.input(|input| input.pointer.any_click())
            && !response.response.contains_pointer();
        if cancel || escape || outside {
            set_ask(ctx, None);
            return None;
        }
        set_ask(ctx, Some(ask));
        None
    }

    /// Write `![alt](url)` over the span the picture occupied, as one undo step.
    pub(crate) fn apply_picture(&mut self, span: std::ops::Range<usize>, alt: &str, url: &str) {
        let written = format!("![{}]({})", alt.trim(), url.trim());
        self.edit_span(span, &written, crate::configure::EditRun::Alone);
    }
}
