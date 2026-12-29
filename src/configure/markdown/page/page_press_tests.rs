//! Where a press counts as a press on the page.
//!
//! The page lays itself out over one tall column and the scroll area shows a window onto it, so
//! the page's rectangles reach past what the reader can see. The toolbar is drawn above that
//! window, in the same layer and the same column, which makes "inside the rectangles" and
//! "visible" two different questions — and only the second one is a press on this page.

use crate::configure::markdown::{flow, map};

/// The top of what the scroll area shows, in points. Everything above it is the toolbar.
const VIEWPORT_TOP: f32 = 60.0;

fn laid(source: &str, origin: egui::Pos2) -> Vec<flow::Drawn> {
    let blocks = map::blocks(source);
    let ctx = egui::Context::default();
    let mut drawn = Vec::new();
    crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        drawn = flow::drawn(ui.ctx(), &blocks, 600.0, egui::FontFamily::Proportional, origin, 13.0);
    });
    drawn
}

/// One frame holding a press at `at`, with the scroll area's viewport as the page's bound.
fn press(
    page: &mut super::Page, source: &str, origin: egui::Pos2, at: egui::Pos2,
) -> Vec<crate::configure::Command> {
    let palette = *crate::theme::active();
    let ctx = egui::Context::default();
    let mut out = Vec::new();
    let input = egui::RawInput {
        events: vec![
            egui::Event::PointerMoved(at),
            egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        ..Default::default()
    };
    crate::test_frame::run(&ctx, input, |ui| {
        ui.set_clip_rect(egui::Rect::from_min_max(
            egui::pos2(0.0, VIEWPORT_TOP),
            egui::pos2(800.0, 600.0),
        ));
        out = page.frame(
            ui,
            source,
            600.0,
            egui::FontFamily::Proportional,
            origin,
            &palette,
            13.0,
            0,
            None,
            &crate::configure::markdown::flow_code_row::CodeRows::default(),
        );
    });
    out
}

fn caret_of(commands: &[crate::configure::Command]) -> Option<usize> {
    commands.iter().find_map(|command| match command {
        crate::configure::Command::Caret { at, .. } => Some(*at),
        _ => None,
    })
}

/// A document scrolled halfway has its earlier lines laid out above the viewport, under the
/// toolbar. A press up there is a press on the toolbar: it must neither move the caret nor ask
/// the page to walk to a line the reader cannot see.
#[test]
fn a_press_on_a_line_scrolled_out_of_view_moves_nothing() {
    let source = "alpha beta\n";
    // Chosen so the only line of the file ends just above the viewport's top edge.
    let origin = egui::pos2(10.0, VIEWPORT_TOP - 30.0);
    let drawn = laid(source, origin);
    let run = drawn.iter().find(|run| run.run.text.contains("beta")).expect("the word").clone();
    assert!(
        run.rect.bottom() < VIEWPORT_TOP,
        "the line is above the viewport: {}",
        run.rect.bottom()
    );
    let mut page = super::Page::new();
    page.place(drawn, source);
    let at = egui::pos2(run.rect.left() + 3.0, run.rect.center().y);
    let commands = press(&mut page, source, origin, at);
    assert_eq!(
        caret_of(&commands),
        None,
        "a press above the viewport belongs to the toolbar: {commands:?}"
    );
}

/// The same page, pressed where it is visible: the caret still lands on the word under the hand.
/// The bound above must not turn into "the page never takes a press".
#[test]
fn a_press_on_a_line_in_view_still_moves_the_caret() {
    let source = "alpha beta\n";
    let origin = egui::pos2(10.0, VIEWPORT_TOP + 10.0);
    let drawn = laid(source, origin);
    let run = drawn.iter().find(|run| run.run.text.contains("beta")).expect("the word").clone();
    assert!(run.rect.top() >= VIEWPORT_TOP, "the word is below the toolbar at {}", run.rect.top());
    let mut page = super::Page::new();
    page.place(drawn, source);
    let at = egui::pos2(run.rect.left() + 3.0, run.rect.center().y);
    let commands = press(&mut page, source, origin, at);
    let caret = caret_of(&commands).expect("the press moves the caret");
    assert!(run.run.source.contains(&caret), "the press landed in the word: {caret}");
}
