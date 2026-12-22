use super::*;
use egui::{Pos2, Rect, Vec2, vec2};

fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 700.0))),
        focused: true,
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.frame_body(ui))
}

#[derive(Clone)]
struct Label {
    text: String,
    pos: Pos2,
    size: Vec2,
}

fn labels(output: &egui::FullOutput) -> Vec<Label> {
    fn gather(shape: &egui::epaint::Shape, out: &mut Vec<Label>) {
        match shape {
            egui::epaint::Shape::Text(text) => out.push(Label {
                text: text.galley.text().to_owned(),
                pos: text.pos,
                size: text.galley.size(),
            }),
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

fn find(labels: &[Label], text: &str) -> Vec<Label> {
    labels.iter().filter(|label| label.text == text).cloned().collect()
}

fn outline_item(labels: &[Label], text: &str) -> Label {
    find(labels, text)
        .into_iter()
        .filter(|label| label.pos.x < 30.0)
        .max_by(|a, b| a.pos.y.partial_cmp(&b.pos.y).unwrap())
        .unwrap_or_else(|| {
            panic!(
                "no outline row for {text}: {:?}",
                labels.iter().map(|l| (&l.text, l.pos)).collect::<Vec<_>>()
            )
        })
}

fn click_events(at: Pos2) -> Vec<egui::Event> {
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    vec![egui::Event::PointerMoved(at), button(true), button(false)]
}

fn wheel(amount: f32) -> egui::Event {
    egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, amount),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    }
}

#[test]
fn the_overview_shows_a_left_outline_for_every_category() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        let output = frame(&ctx, &mut app, Vec::new());
        let shown = labels(&output);
        for group in GROUPS {
            let label = i18n::t(group);
            let rows = find(&shown, &label);
            assert!(
                rows.iter().any(|row| row.pos.x < 30.0) && rows.iter().any(|row| row.pos.x >= 30.0),
                "expected an outline row and page text for {label}: {:?}",
                rows.iter().map(|row| row.pos).collect::<Vec<_>>()
            );
        }
        assert_eq!(app.settings_page.outline.active, Some(GROUPS[0]));

        app.settings_page.query = "renderer".to_owned();
        let _ = frame(&ctx, &mut app, Vec::new());
        let shown = labels(&frame(&ctx, &mut app, Vec::new()));
        let editor = i18n::t(GROUPS[1]);
        assert!(
            find(&shown, &editor).iter().all(|row| row.pos.x > 140.0),
            "search results leave the outline out: {:?}",
            find(&shown, &editor).iter().map(|row| row.pos).collect::<Vec<_>>()
        );
    });
}

#[test]
fn clicking_an_outline_row_jumps_to_that_group() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        let _ = frame(&ctx, &mut app, Vec::new());
        let shown = labels(&frame(&ctx, &mut app, Vec::new()));
        let target = outline_item(&shown, &i18n::t(GROUPS[3]));
        let at = target.pos + target.size * 0.5;
        let _ = frame(&ctx, &mut app, click_events(at));
        let _ = frame(&ctx, &mut app, Vec::new());
        let output = frame(&ctx, &mut app, Vec::new());
        assert!(
            app.settings_page.outline.offset > 0.0,
            "the page did not scroll: offset {}",
            app.settings_page.outline.offset
        );
        assert_eq!(app.settings_page.outline.active, Some(GROUPS[3]));
        let shown = labels(&output);
        let title = i18n::t(GROUPS[3]);
        assert!(
            find(&shown, &title).iter().any(|row| row.pos.x > 140.0 && row.pos.y < 360.0),
            "the target heading is not near the viewport top: {:?}",
            find(&shown, &title).iter().map(|row| row.pos).collect::<Vec<_>>()
        );
    });
}

#[test]
fn scrolling_keeps_the_outline_and_the_sticky_heading_current() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        let _ = frame(&ctx, &mut app, vec![egui::Event::PointerMoved(egui::pos2(500.0, 450.0))]);
        for _ in 0..6 {
            let _ = frame(&ctx, &mut app, vec![wheel(-1200.0)]);
        }
        for _ in 0..8 {
            let _ = frame(&ctx, &mut app, Vec::new());
        }
        assert!(app.settings_page.outline.offset > 0.0);
        assert_eq!(app.settings_page.outline.active, Some(GROUPS[3]));
        let output = frame(&ctx, &mut app, Vec::new());
        let shown = labels(&output);
        let title = i18n::t(GROUPS[3]);
        assert!(
            find(&shown, &title).iter().any(|row| row.pos.x > 140.0 && row.pos.y < 360.0),
            "no sticky heading at the top: {:?}",
            find(&shown, &title).iter().map(|row| row.pos).collect::<Vec<_>>()
        );
    });
}
