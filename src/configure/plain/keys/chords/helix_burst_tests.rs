//! The burst queue: one press per call, the rest kept, and the named keys held for the last one.

use crate::app::helix_burst;

fn session() -> crate::configure::plain::session::PlainSession {
    Default::default()
}

fn ctx() -> egui::Context {
    egui::Context::default()
}

#[test]
fn a_lone_character_comes_back_at_once() {
    let mut session = session();
    let ctx = ctx();
    let (chars, escape, enter, backspace) =
        helix_burst::next(&ctx, &mut session, vec!['a'], false, false, false);
    assert_eq!(chars, vec!['a']);
    assert!(!escape && !enter && !backspace);
    assert!(!helix_burst::pending(&session), "nothing is left over");
}

#[test]
fn a_burst_gives_one_press_per_call() {
    let mut session = session();
    let ctx = ctx();
    let (first, _, _, _) =
        helix_burst::next(&ctx, &mut session, vec!['m', 'i'], false, false, false);
    assert_eq!(first, vec!['m'], "the press that opens the prefix runs alone");
    assert!(helix_burst::pending(&session), "`i` waits for the next pass");
    let (second, _, _, _) = helix_burst::next(&ctx, &mut session, Vec::new(), false, false, false);
    assert_eq!(second, vec!['i']);
    assert!(!helix_burst::pending(&session));
}

#[test]
fn the_named_keys_belong_to_the_last_press() {
    let mut session = session();
    let ctx = ctx();
    let (chars, escape, enter, backspace) =
        helix_burst::next(&ctx, &mut session, vec!['w', 'q'], false, true, false);
    assert_eq!(chars, vec!['w']);
    assert!(!enter, "Enter does not belong to `w`");
    assert!(!escape && !backspace);
    let (chars, escape, enter, backspace) =
        helix_burst::next(&ctx, &mut session, Vec::new(), false, false, false);
    assert_eq!(chars, vec!['q']);
    assert!(enter, "Enter belongs to the press it followed");
    assert!(!escape && !backspace);
}

#[test]
fn an_empty_frame_keeps_a_held_escape() {
    let mut session = session();
    let ctx = ctx();
    let (chars, escape, _, _) =
        helix_burst::next(&ctx, &mut session, Vec::new(), true, false, false);
    assert!(chars.is_empty());
    assert!(escape);
    assert!(!helix_burst::pending(&session));
}

#[test]
fn a_named_key_does_not_linger_into_the_next_burst() {
    let mut session = session();
    let ctx = ctx();
    let (chars, escape, enter, backspace) =
        helix_burst::next(&ctx, &mut session, Vec::new(), true, true, true);
    assert!(chars.is_empty());
    assert!(escape && enter && backspace);
    assert!(!helix_burst::pending(&session));
    let (chars, escape, enter, backspace) =
        helix_burst::next(&ctx, &mut session, vec!['a'], false, false, false);
    assert_eq!(chars, vec!['a']);
    assert!(
        !escape && !enter && !backspace,
        "the next frame's text does not inherit old named keys"
    );
}
