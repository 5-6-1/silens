//! The full-width tint and accent bar behind a quote.

use super::flow::Drawn;
use super::map;

/// Record the column the quote occupies without claiming any source characters.
pub(crate) fn start(index: usize, origin: egui::Pos2, width: f32) -> Drawn {
    Drawn {
        run: map::Run {
            text: String::new(),
            source: 0..0,
            style: map::Style::Plain,
            url: None,
            picture: None,
        },
        rect: egui::Rect::from_min_size(origin, egui::vec2(width, 0.0)),
        block: index,
        galley: None,
        cell: None,
    }
}

/// Match the reference frame: five points of vertical inset and a three-point accent bar.
pub(crate) fn chrome(
    anchor: Option<&Drawn>, area: egui::Rect, palette: &crate::theme::Palette,
) -> Vec<(egui::Rect, egui::Color32)> {
    let left = anchor.map_or(area.left() - 14.0, |run| run.rect.left());
    let right = anchor.map_or(area.right() + 8.0, |run| run.rect.right());
    let surface = egui::Rect::from_min_max(
        egui::pos2(left, area.top() - 5.0),
        egui::pos2(right, area.bottom() + 5.0),
    );
    let accent = palette.text.gamma_multiply(0.40);
    let tint = egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 22);
    let bar = egui::Rect::from_min_size(
        egui::pos2(surface.left() + 2.0, surface.top() + 2.0),
        egui::vec2(3.0, (surface.height() - 4.0).max(3.0)),
    );
    vec![(surface, tint), (bar, accent)]
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_quote_surface_uses_the_whole_column() {
        let anchor = super::start(0, egui::pos2(20.0, 30.0), 500.0);
        let text = egui::Rect::from_min_size(egui::pos2(34.0, 30.0), egui::vec2(80.0, 24.0));
        let furniture = super::chrome(Some(&anchor), text, crate::theme::active());
        assert_eq!(furniture.len(), 2);
        assert_eq!(furniture[0].0.left(), 20.0);
        assert_eq!(furniture[0].0.right(), 520.0);
        assert_eq!(furniture[0].0.top(), 25.0);
        assert_eq!(furniture[0].0.bottom(), 59.0);
        assert_eq!(furniture[1].0.width(), 3.0);
        assert_eq!(furniture[0].1.a(), 22);
    }
}
