//! `gn` / `gp` park a buffer switch, and the window takes it once.
use super::super::helix_tabs;

fn session() -> crate::configure::plain::session::PlainSession {
    Default::default()
}

#[test]
fn a_parked_switch_is_taken_exactly_once() {
    let mut session = session();
    assert_eq!(helix_tabs::take(&mut session), None, "nothing is parked yet");
    helix_tabs::request(&mut session, true);
    assert_eq!(helix_tabs::take(&mut session), Some(true));
    assert_eq!(helix_tabs::take(&mut session), None, "the take consumed it");
}

#[test]
fn the_direction_survives_the_park() {
    let mut session = session();
    helix_tabs::request(&mut session, false);
    assert_eq!(helix_tabs::take(&mut session), Some(false), "`gp` goes backwards");
}
