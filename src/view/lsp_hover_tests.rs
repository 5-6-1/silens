//! Mouse selection inside the hover card's code blocks.

use super::{PopupFootprint, popup_window};
use crate::lsp::{ListView, Popup, PopupKind};
use egui::{Pos2, RawInput, Rect, pos2};

fn screen() -> Rect {
    Rect::from_min_max(pos2(0.0, 0.0), pos2(1400.0, 1000.0))
}

fn hover(text: &str) -> Popup {
    Popup {
        kind: PopupKind::Hover,
        items: Vec::new(),
        candidates: Vec::new(),
        query: String::new(),
        text: text.to_string(),
        selected: 0,
        title: String::new(),
        automatic: false,
        origin: None,
    }
}

fn draw_with_events(
    ctx: &egui::Context, popup: &Popup, anchor: Pos2, footprint: &mut PopupFootprint,
    list: &mut Option<ListView>, screen: Rect, events: Vec<egui::Event>,
) -> (super::PopupDraw, egui::FullOutput) {
    let raw = RawInput { screen_rect: Some(screen), events, ..Default::default() };
    let mut drawn = None;
    let mut output = ctx.run_ui(raw, |ui| {
        drawn = Some(popup_window(popup, ui.ctx(), Some(anchor), false, footprint, list));
    });
    // The test never uploads textures; dropping an un-applied delta can panic during unwinding.
    output.textures_delta.clear();
    (drawn.expect("the popup draws every frame"), output)
}

fn find_text_rect(shapes: &[egui::epaint::ClippedShape], needle: &str) -> Option<Rect> {
    fn walk(shape: &egui::epaint::Shape, needle: &str) -> Option<Rect> {
        match shape {
            egui::epaint::Shape::Text(text) => {
                let galley = &text.galley;
                galley.job.text.contains(needle).then(|| {
                    Rect::from_min_size(text.pos + galley.rect.min.to_vec2(), galley.rect.size())
                })
            }
            egui::epaint::Shape::Vec(list) => list.iter().find_map(|inner| walk(inner, needle)),
            _ => None,
        }
    }
    shapes.iter().find_map(|clipped| walk(&clipped.shape, needle))
}

fn painted_texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
    fn walk(shape: &egui::epaint::Shape, out: &mut Vec<String>) {
        match shape {
            egui::epaint::Shape::Text(text) => out.push(text.galley.job.text.clone()),
            egui::epaint::Shape::Vec(list) => list.iter().for_each(|inner| walk(inner, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    shapes.iter().for_each(|clipped| walk(&clipped.shape, &mut out));
    out
}

#[test]
fn code_in_a_hover_card_can_be_selected_and_copied() {
    let ctx = egui::Context::default();
    let mut footprint = PopupFootprint::default();
    let mut list = None;
    let anchor = pos2(120.0, 120.0);
    let popup = hover("```rust\nlet answer = 42;\n```\n\nDocumentation text.");
    // A new egui Area spends its first frame measuring; paint once more before reading shapes.
    let _ = draw_with_events(&ctx, &popup, anchor, &mut footprint, &mut list, screen(), Vec::new());
    let (_, first) =
        draw_with_events(&ctx, &popup, anchor, &mut footprint, &mut list, screen(), Vec::new());
    let texts = painted_texts(&first.shapes);
    let code = find_text_rect(&first.shapes, "let answer")
        .unwrap_or_else(|| panic!("code text is painted: {texts:?}"));
    let from = pos2(code.left() + 1.0, code.center().y);
    let to = pos2(code.right() - 1.0, code.center().y);
    let _ = draw_with_events(
        &ctx,
        &popup,
        anchor,
        &mut footprint,
        &mut list,
        screen(),
        vec![
            egui::Event::PointerMoved(from),
            egui::Event::PointerButton {
                pos: from,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let _ = draw_with_events(
        &ctx,
        &popup,
        anchor,
        &mut footprint,
        &mut list,
        screen(),
        vec![egui::Event::PointerMoved(to)],
    );
    let _ = draw_with_events(
        &ctx,
        &popup,
        anchor,
        &mut footprint,
        &mut list,
        screen(),
        vec![
            egui::Event::PointerMoved(to),
            egui::Event::PointerButton {
                pos: to,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    // Ctrl+C reaches the card as a Copy event; the card selection is what lands on the clipboard.
    let (_, copied) = draw_with_events(
        &ctx,
        &popup,
        anchor,
        &mut footprint,
        &mut list,
        screen(),
        vec![egui::Event::Copy],
    );
    let text = copied.platform_output.commands.iter().find_map(|command| match command {
        egui::OutputCommand::CopyText(text) => Some(text.clone()),
        _ => None,
    });
    assert_eq!(text.as_deref(), Some("let answer = 42;"));
}
