//! A fenced code block's own row and paper, measured like the reference viewer.

use super::flow::Drawn;
use super::map;

/// Start a fence at `y`. The returned run records the whole surface's width; it is not source
/// text, so its empty source range can never select or edit the fence's delimiters.
pub(crate) fn start(
    ui: &mut egui::Ui, block: &map::Block, index: usize, origin: egui::Pos2, width: f32,
) -> Drawn {
    let language = block.lang.as_deref().filter(|language| !language.is_empty());
    let small = egui::TextStyle::Small.resolve(ui.style());
    let height = language.map_or(0.0, |_| small.size + 4.0);
    let rect = egui::Rect::from_min_size(origin, egui::vec2(width, height));
    if let Some(language) = language {
        let monospace = egui::TextStyle::Monospace.resolve(ui.style());
        ui.painter().text(
            egui::pos2(rect.left() + 10.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            language,
            egui::FontId::new(small.size, monospace.family),
            ui.visuals().weak_text_color(),
        );
        copy_button(ui, block, rect);
    }
    Drawn {
        run: map::Run {
            text: language.unwrap_or_default().to_owned(),
            source: block.source.start..block.source.start,
            style: map::Style::Plain,
            url: None,
            picture: None,
        },
        rect,
        block: index,
        galley: None,
    }
}

/// The reference fence's copy button lives on the language row and copies the visible code.
fn copy_button(ui: &mut egui::Ui, block: &map::Block, row: egui::Rect) {
    let spacing = ui.spacing();
    let position = egui::pos2(
        row.right() - spacing.icon_width * 0.5 - spacing.button_padding.x,
        row.center().y,
    );
    let id = ui.make_persistent_id(("markdown-copy", block.source.start));
    let copied = ui.memory_mut(|memory| *memory.data.get_temp_mut_or_default::<bool>(id));
    let response = ui
        .put(
            egui::Rect { min: position, max: position },
            egui::Button::new(if copied { "✔" } else { "🗐" })
                .small()
                .frame(false)
                .fill(egui::Color32::TRANSPARENT),
        )
        .on_hover_cursor(ui.visuals().interact_cursor.unwrap_or(egui::CursorIcon::Default));
    if copied && !response.hovered() {
        ui.memory_mut(|memory| *memory.data.get_temp_mut_or_default(id) = false);
    }
    if response.clicked() {
        ui.memory_mut(|memory| *memory.data.get_temp_mut_or_default(id) = true);
        ui.copy_text(block.text());
    }
}

/// Paint the surface and the language row's separator below the code. The real flow provides an
/// anchor; the source-only estimator keeps its older, text-sized fallback for caret tests.
pub(crate) fn chrome(
    anchor: Option<&Drawn>, area: egui::Rect, palette: &crate::theme::Palette,
) -> Vec<(egui::Rect, egui::Color32)> {
    let Some(anchor) = anchor else {
        return vec![(
            egui::Rect::from_min_max(
                egui::pos2(area.left() - 8.0, area.top() - 4.0),
                egui::pos2(area.right() + 8.0, area.bottom() + 4.0),
            ),
            palette.code_surface(),
        )];
    };
    let surface = egui::Rect::from_min_max(
        anchor.rect.min,
        egui::pos2(anchor.rect.right(), area.bottom() + 8.0),
    );
    let mut furniture = vec![(surface, palette.code_surface())];
    if anchor.rect.height() > 0.0 {
        furniture.push((
            egui::Rect::from_min_size(
                egui::pos2(surface.left(), anchor.rect.bottom()),
                egui::vec2(surface.width(), 1.0),
            ),
            palette.border,
        ));
    }
    furniture
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_language_row_and_paper_use_the_reference_insets() {
        let context = egui::Context::default();
        let source = "```rust\nfn main() {}\n```\n";
        let blocks = map::blocks(source);
        let mut anchor = None;
        let output = crate::test_frame::run(&context, Default::default(), |ui| {
            anchor = Some(start(ui, &blocks[0], 0, egui::pos2(20.0, 30.0), 300.0));
        });
        let anchor = anchor.expect("a fence anchor");
        let small = egui::TextStyle::Small.resolve(&egui::Style::default());
        assert_eq!(anchor.run.text, "rust");
        assert!(anchor.run.source.is_empty());
        assert_eq!(
            anchor.rect,
            egui::Rect::from_min_size(egui::pos2(20.0, 30.0), egui::vec2(300.0, small.size + 4.0),)
        );
        let code = egui::Rect::from_min_size(egui::pos2(30.0, 54.0), egui::vec2(100.0, 20.0));
        let furniture = chrome(Some(&anchor), anchor.rect.union(code), crate::theme::active());
        assert_eq!(furniture.len(), 2);
        assert_eq!(furniture[0].0.left(), 20.0);
        assert_eq!(furniture[0].0.right(), 320.0);
        assert_eq!(furniture[0].0.top(), 30.0);
        assert_eq!(furniture[0].0.bottom(), code.bottom() + 8.0);
        assert_eq!(furniture[1].0.top(), anchor.rect.bottom());
        assert_eq!(furniture[1].0.width(), 300.0);
        assert!(output.shapes.iter().any(|shape| has_text(&shape.shape, "rust")));
    }

    fn has_text(shape: &egui::Shape, needle: &str) -> bool {
        match shape {
            egui::Shape::Text(text) => text.galley.text().contains(needle),
            egui::Shape::Vec(shapes) => shapes.iter().any(|shape| has_text(shape, needle)),
            _ => false,
        }
    }
}
