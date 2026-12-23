//! The caption's three window buttons, drawn as spare line marks.

use crate::*;

#[derive(Clone, Copy)]
enum Button {
    Close,
    ToggleMaximize,
    Minimize,
}

/// Draw close, maximize/restore and minimize at the right end of `rect`; returns where the
/// group begins so the tab strip can stop in front of it.
pub(super) fn show(ui: &mut egui::Ui, ctx: &egui::Context, rect: egui::Rect) -> f32 {
    let group_left = rect.right() - theme::WINDOW_BTN_W * 3.0;
    ui.painter().vline(
        group_left,
        (rect.top() + 7.0)..=(rect.bottom() - 7.0),
        egui::Stroke::new(1.0, theme::border()),
    );
    let maximized = ctx.input(|input| input.viewport().maximized.unwrap_or(false));
    let mut x = rect.right();
    for button in [Button::Close, Button::ToggleMaximize, Button::Minimize] {
        let area = egui::Rect::from_min_max(
            egui::pos2(x - theme::WINDOW_BTN_W, rect.top()),
            egui::pos2(x, rect.bottom()),
        );
        x -= theme::WINDOW_BTN_W;
        let name = match button {
            Button::Close => "close",
            Button::ToggleMaximize => "maximize",
            Button::Minimize => "minimize",
        };
        let response = ui.interact(area, egui::Id::unique(("winbtn", name)), egui::Sense::click());
        let close = matches!(button, Button::Close);
        let hovered = response.hovered();
        if hovered {
            let fill = if close { theme::close_hover() } else { theme::hover() };
            ui.painter().rect_filled(area.shrink2(egui::vec2(2.0, 3.0)), theme::radius_sm(), fill);
        }
        let ink = if hovered && close {
            theme::card()
        } else if close {
            theme::text()
        } else {
            theme::text2()
        };
        paint(ui.painter(), area.center(), &button, maximized, ink);
        let hint = match button {
            Button::Close => i18n::t("win-close-app"),
            Button::ToggleMaximize => i18n::t("win-maximize"),
            Button::Minimize => i18n::t("win-minimize"),
        };
        if response.on_hover_text(hint).clicked() {
            let command = match button {
                Button::Close => egui::ViewportCommand::Close,
                Button::ToggleMaximize => egui::ViewportCommand::Maximized(!maximized),
                Button::Minimize => egui::ViewportCommand::Minimized(true),
            };
            ctx.send_viewport_cmd(command);
        }
    }
    group_left
}

fn paint(
    painter: &egui::Painter, center: egui::Pos2, button: &Button, maximized: bool,
    ink: egui::Color32,
) {
    let stroke = egui::Stroke::new(1.15, ink);
    let line = |a: egui::Vec2, b: egui::Vec2| {
        painter.line_segment([center + a, center + b], stroke);
    };
    match button {
        Button::Close => {
            line(egui::vec2(-4.5, -4.5), egui::vec2(4.5, 4.5));
            line(egui::vec2(4.5, -4.5), egui::vec2(-4.5, 4.5));
        }
        Button::Minimize => line(egui::vec2(-5.0, 0.5), egui::vec2(5.0, 0.5)),
        Button::ToggleMaximize if !maximized => {
            let square = egui::Rect::from_center_size(center, egui::vec2(10.0, 10.0));
            painter.rect_stroke(square, 1.5, stroke, egui::StrokeKind::Inside);
        }
        Button::ToggleMaximize => {
            // Two pages, the front one hiding the back one's covered sides. Leaving those sides
            // out is what keeps the mark from becoming a tangle at caption size.
            let front =
                egui::Rect::from_min_size(center + egui::vec2(-5.0, -2.0), egui::vec2(8.0, 8.0));
            line(egui::vec2(-2.0, -5.5), egui::vec2(6.0, -5.5));
            line(egui::vec2(6.0, -5.5), egui::vec2(6.0, 2.5));
            line(egui::vec2(6.0, 2.5), egui::vec2(3.0, 2.5));
            line(egui::vec2(-2.0, -5.5), egui::vec2(-2.0, -3.0));
            painter.rect_stroke(front, 1.2, stroke, egui::StrokeKind::Inside);
        }
    }
}
