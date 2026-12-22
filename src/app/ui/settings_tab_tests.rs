//! Settings is one special tab: it sits on the strip, yields to documents, and closes alone.

use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};

fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 900.0))),
        focused: true,
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.frame_body(ui))
}

fn labels(output: &egui::FullOutput) -> Vec<(String, Pos2)> {
    fn gather(shape: &egui::epaint::Shape, out: &mut Vec<(String, Pos2)>) {
        match shape {
            egui::epaint::Shape::Text(text) => {
                out.push((text.galley.text().to_owned(), text.pos + text.galley.size() * 0.5));
            }
            egui::epaint::Shape::Vec(shapes) => {
                for shape in shapes {
                    gather(shape, out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &output.shapes {
        gather(&clipped.shape, &mut out);
    }
    out
}

#[test]
fn settings_appears_as_a_single_tab_and_yields_to_documents() {
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        let ctx = egui::Context::default();
        let mut app = crate::App::new();
        app.open_settings();
        app.open_settings();
        let shown = labels(&frame(&ctx, &mut app, Vec::new()));
        assert_eq!(
            shown.iter().filter(|(text, _)| text == "Settings").count(),
            2,
            "one Settings chip on the strip and one page heading: {shown:?}"
        );

        app.new_untitled();
        assert!(!app.settings_page.open, "a new document replaces the settings tab");
        assert_eq!(app.tabs.len(), 1);
        app.open_settings();
        app.activate(0);
        assert!(!app.settings_page.open, "activating a document leaves settings");
        app.open_settings();
        app.close_settings();
        assert!(!app.settings_page.open, "closing the special tab returns to the document");
        let closed = labels(&frame(&ctx, &mut app, Vec::new()));
        assert!(!closed.iter().any(|(text, _)| text == "Settings"), "{closed:?}");
    });
}

#[test]
fn the_settings_chip_close_button_closes_only_settings() {
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        let ctx = egui::Context::default();
        let mut app = crate::gui::harness::app_with("document words");
        app.open_settings();
        let shown = labels(&frame(&ctx, &mut app, Vec::new()));
        let (_, tab_title) = shown
            .iter()
            .filter(|(text, _)| text == "Settings")
            .min_by(|a, b| a.1.y.total_cmp(&b.1.y))
            .expect("settings tab title");
        let title_w = ctx.fonts_mut(|fonts| {
            fonts
                .layout_no_wrap(
                    "Settings".to_owned(),
                    egui::FontId::proportional(12.5),
                    egui::Color32::WHITE,
                )
                .size()
                .x
        });
        let width = (title_w + 74.0).clamp(96.0, 260.0);
        // The chip paints its title 18 px from its left edge, then its × at right - 14.
        let close_at = Pos2::new(tab_title.x - title_w * 0.5 - 18.0 + width - 14.0, tab_title.y);
        let button = |pressed| Event::PointerButton {
            pos: close_at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let _ =
            frame(&ctx, &mut app, vec![Event::PointerMoved(close_at), button(true), button(false)]);
        assert!(!app.settings_page.open, "× closes the settings tab");
        assert_eq!(app.tabs.len(), 1, "the document behind it stays open");
        assert_eq!(app.active, 0);
    });
}
