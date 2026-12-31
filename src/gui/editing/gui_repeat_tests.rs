//! `Alt-.` repeats the last motion, driven the way a frame drives it.
//!
//! The translator stores a motion only where hx calls `apply_motion`; in this editor that is
//! `f` / `t`, so the test moves with `f` and checks that the same motion runs a second time.
//! Kept in a file of its own so `gui_status_tests` stays inside the line budget.

use egui::{Pos2, Rect, vec2};

fn input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 700.0))),
        events,
        ..Default::default()
    }
}

fn step(
    ctx: &egui::Context, session: &mut crate::configure::plain::session::PlainSession,
    doc: &mut crate::app::doc::Doc, events: Vec<egui::Event>,
) {
    crate::test_frame::run(ctx, input(events), |ui| {
        crate::app::helix_run::publish(session, true);
        crate::app::helix_run::keys(ui, session, doc);
    });
}

fn typed(text: &str) -> egui::Event {
    egui::Event::Text(text.to_owned())
}

fn alt(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers { alt: true, ..Default::default() },
    }
}

#[test]
fn alt_period_finds_the_next_character_again() {
    let ctx = egui::Context::default();
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = crate::app::doc::Doc::new("a.b.c\n".to_owned());
    step(&ctx, &mut session, &mut doc, vec![typed("f"), typed(".")]);
    assert_eq!(doc.selection(), Some((0, 2)), "the first `.` was not found");
    step(&ctx, &mut session, &mut doc, vec![alt(egui::Key::Period)]);
    assert_eq!(
        doc.selection(),
        Some((1, 4)),
        "the repeat did not search on from where the first find stopped: hx leaves `ac` after \
         `f. Alt-. d` on `a.b.c`"
    );
}

#[test]
fn alt_period_without_a_motion_to_repeat_changes_nothing() {
    let ctx = egui::Context::default();
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = crate::app::doc::Doc::new("a.b.c\n".to_owned());
    step(&ctx, &mut session, &mut doc, vec![alt(egui::Key::Period)]);
    assert_eq!(doc.selection(), None);
    assert_eq!(doc.text(), "a.b.c\n");
}
