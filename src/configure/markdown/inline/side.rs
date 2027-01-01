//! The Markdown link dialog: what it asks, where it sits, and the card it draws.
//!
//! The dialog lives in the Markdown session that opened it. The configuration only hands the
//! words and the address back; the shell writes them into the buffer it owns.

use crate::i18n;
use crate::*;
use super::MarkdownRender;

/// What the link dialog is asking: the words the link shows, and where it points.
///
/// The words start as the selection, which is why the dialog has a field for them at all — a reader
/// who runs `Ctrl+K` on nothing needs somewhere to type.
#[derive(Clone, Debug, Default)]
pub(crate) struct LinkAsk {
    pub(crate) text: String,
    pub(crate) url: String,
    /// When the card went up. The click that opened it is still in the frame's input while the
    /// card first draws, and without this grace that same click reads as a click outside and
    /// closes the dialog in the frame it appeared.
    pub(crate) opened: f64,
}

impl MarkdownRender {
    /// Open, update, or (`None`) close the link dialog on this session.
    pub(crate) fn set_link_ask(&mut self, ctx: &egui::Context, ask: Option<LinkAsk>) {
        if let Some(mut ask) = ask {
            // The first call stamps when the card went up; the per-frame updates keep that stamp.
            if ask.opened == 0.0 {
                ask.opened = crate::configure::input_facts::InputFacts::capture(ctx).time();
            }
            self.link_ask = Some(ask);
        } else {
            self.link_ask = None;
        }
    }
}

/// Where the dialog sits: the middle of the window, offset so the card hangs around the centre.
fn centre(ctx: &egui::Context) -> egui::Pos2 {
    let screen = ctx.content_rect();
    egui::pos2(screen.center().x - 190.0, screen.center().y - 100.0)
}

/// What the reader has typed so far, if the dialog is open.
#[cfg(test)]
pub(crate) fn ask(render: &MarkdownRender) -> Option<LinkAsk> {
    render.link_ask.clone()
}

/// Draw the link dialog and answer what the reader asked for.
///
/// Returns the words and the address when 插入 was pressed; the caller writes them, because
/// only it can reach the document. The dialog lives in the Markdown session that opened it.
pub(crate) fn modal(ctx: &egui::Context, asked: &mut Option<LinkAsk>) -> Option<(String, String)> {
    let mut ask = asked.take()?;
    if ask.opened == 0.0 {
        ask.opened = crate::configure::input_facts::InputFacts::capture(ctx).time();
    }
    let title = egui::RichText::new(i18n::t("side-link")).size(15.0);
        let mut insert = false;
        let mut cancel = false;
        // A card of our own rather than `egui::Modal`: the modal opens in a new layer that does not
        // take the focus the dialog hands out, so the reader's first keystroke went to the body.
        let area = egui::Area::new(egui::Id::unique("link-modal"))
            .order(egui::Order::Foreground)
            .fixed_pos(centre(ctx));
        let response = area.show(ctx, |ui| {
            // Read the key before any widget can consume it: a single-line field swallows Enter.
            let enter = crate::configure::input_facts::InputFacts::capture(ui.ctx())
                .pressed(egui::Key::Enter);
            let card = egui::Frame::new()
                .fill(theme::surface(theme::Surface::High))
                .stroke(egui::Stroke::new(1.0, theme::border()))
                .corner_radius(theme::radius_md())
                .inner_margin(10.0);
            card.show(ui, |ui| {
                ui.set_min_width(360.0);
                ui.label(title);
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(i18n::t("side-text")).size(12.0).color(theme::text2()),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut ask.text)
                        .align(egui::Align2::LEFT_TOP)
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(4.0);
                ui.label(egui::RichText::new(i18n::t("side-url")).size(12.0).color(theme::text2()));
                let url = egui::TextEdit::singleline(&mut ask.url)
                    .align(egui::Align2::LEFT_TOP)
                    .hint_text(i18n::t("side-url-hint"))
                    .desired_width(f32::INFINITY);
                let url = ui.add(url);
                // The card is the only thing on screen that wants the keyboard while it is up.
                if !url.has_focus() && !url.lost_focus() {
                    url.request_focus();
                }
                if enter && !ask.url.trim().is_empty() {
                    insert = true;
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    // 插入 stays disabled while the address is empty, the way Notepad's does.
                    if ui
                        .add_enabled(
                            !ask.url.trim().is_empty(),
                            egui::Button::new(i18n::t("dialog-insert")),
                        )
                        .clicked()
                    {
                        insert = true;
                    }
                    if ui.button(i18n::t("dialog-cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
        });

    if insert && !ask.url.trim().is_empty() {
        return Some((ask.text, ask.url));
    }
        let facts = crate::configure::input_facts::InputFacts::capture(ctx);
        let escape = facts.pressed(egui::Key::Escape);
        let now = facts.time();
        let clicked_outside = now > ask.opened + 0.1
            && facts.pointer_any_click()
            && !response.response.contains_pointer();
    if cancel || escape || clicked_outside {
        None
    } else {
        *asked = Some(ask);
        None
    }
}
