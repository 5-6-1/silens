//! The floating layers a configuration draws for itself.
//!
//! The shell owns the ones about tabs and files: an unsaved document, the shortcut sheet.
//! Everything else belongs to the configuration that needs it — a layout card, a link address,
//! a block menu — and they all come from one recipe here, so a configuration cannot drift from
//! the rest of the chrome.
//!
//! No caller: configurations currently draw their own floating layers through
//! `Configure::overlays`; this scope is unused.

#![allow(dead_code)]

use crate::theme;

/// The scope a configuration draws its own floating layers in.
///
/// It hands out an id namespace, so two configurations may each own a "menu", and the two
/// shapes the chrome has: a card, which leaves the body usable behind it, and a modal, which
/// takes the pointer and dims the body until it closes.
pub(crate) struct OverlayScope<'a> {
    ctx: &'a egui::Context,
    owner: &'static str,
}

impl<'a> OverlayScope<'a> {
    pub(crate) fn new(ctx: &'a egui::Context, owner: &'static str) -> Self {
        Self { ctx, owner }
    }

    /// The frame's context, for a layer that needs input or asks for a repaint.
    pub(crate) fn ctx(&self) -> &'a egui::Context {
        self.ctx
    }

    /// One id per configuration and name: `("Markdown", "link")` never meets `("默认", "link")`.
    pub(crate) fn id(&self, name: &str) -> egui::Id {
        egui::Id::unique((self.owner, name))
    }

    /// The look every layer shares: the floating surface, the chrome's hairline and radius.
    fn shell(&self) -> egui::Frame {
        let palette = theme::active();
        egui::Frame::new()
            .fill(theme::surface(theme::Surface::High))
            .stroke(egui::Stroke::new(1.0, palette.border))
            .corner_radius(theme::radius_md())
            .inner_margin(10.0)
    }

    /// A card whose top-left corner sits at `anchor`, drawn by `body`; the body behind it stays
    /// usable, which is what makes it a card and not a dialog.
    pub(crate) fn card<R>(
        &self, name: &str, anchor: egui::Pos2, body: impl FnOnce(&mut egui::Ui) -> R,
    ) -> R {
        let mut answer = None;
        egui::Area::new(self.id(name)).order(egui::Order::Foreground).fixed_pos(anchor).show(
            self.ctx,
            |ui| {
                answer = Some(self.shell().show(ui, body).inner);
            },
        );
        answer.expect("the body runs once")
    }

    /// A modal `size` big in the middle of the window: it dims the body and takes the pointer.
    /// `body` draws the dialog; whoever calls this decides from its answer whether it closes.
    pub(crate) fn modal<R>(
        &self, name: &str, size: egui::Vec2, body: impl FnOnce(&mut egui::Ui) -> R,
    ) -> R {
        let screen = self.ctx.content_rect();
        // The dim first, so a click outside the dialog lands on something that is not the body.
        egui::Area::new(self.id("dim")).order(egui::Order::Foreground).fixed_pos(screen.min).show(
            self.ctx,
            |ui| {
                let (rect, _) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
                ui.painter().rect_filled(rect, 0.0, egui::Color32::from_black_alpha(64));
            },
        );
        let rect = egui::Rect::from_center_size(screen.center(), size);
        self.card(name, rect.min, |ui| {
            ui.set_width((size.x - 20.0).max(0.0));
            body(ui)
        })
    }
}
