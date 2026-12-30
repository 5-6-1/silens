//! The paint of the bottom strip and prompt row. Their widgets and the facts they show belong to
//! the shell (`app::ui::chrome::strip` and `app::ui::chrome::hints`).

use crate::theme;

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
