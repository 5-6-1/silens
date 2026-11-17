//! `gn` / `gp` park a buffer switch, and the window takes it once.
use super::super::helix_tabs;

fn ctx() -> egui::Context {
    egui::Context::default()
}

#[test]
fn a_parked_switch_is_taken_exactly_once() {
    let ctx = ctx();
    assert_eq!(helix_tabs::take(&ctx), None, "nothing is parked yet");
    helix_tabs::request(&ctx, true);
    assert_eq!(helix_tabs::take(&ctx), Some(true));
    assert_eq!(helix_tabs::take(&ctx), None, "the take consumed it");
}

#[test]
fn the_direction_survives_the_park() {
    let ctx = ctx();
    helix_tabs::request(&ctx, false);
    assert_eq!(helix_tabs::take(&ctx), Some(false), "`gp` goes backwards");
}
