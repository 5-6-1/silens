//! Ownership is a pure question about a key and a mode, so the tables are read directly.

use super::super::{helix_chords, helix_insert_keys, helix_page};
use egui::{Key, Modifiers};

#[test]
fn the_normal_mode_chords_hx_binds_are_his() {
    for key in [Key::A, Key::X, Key::C, Key::O, Key::I] {
        assert!(helix_chords::owns(key), "{key:?} is one of hx's chords");
    }
    for key in [Key::B, Key::F, Key::U, Key::D] {
        assert!(helix_page::owns(key), "{key:?} is one of hx's page chords");
    }
}

/// The keys a helix user still needs the window for: none of them may be swallowed by hx.
#[test]
fn saving_finding_quick_open_and_the_tabs_stay_the_windows() {
    for key in [
        Key::S, // save
        Key::P, // quick open
        Key::N, // new
        Key::W, // close (normal mode)
        Key::R, // rename
        Key::Z, // undo
        Key::E, // toggle the mode
        Key::L, // go to line
        Key::G, // find next (shifted)
    ] {
        assert!(!helix_chords::owns(key), "{key:?} must reach the classic table");
        assert!(!helix_page::owns(key), "{key:?} must reach the classic table");
    }
}

#[test]
fn insert_mode_keeps_its_own_editing_chords() {
    for key in [Key::W, Key::U, Key::K, Key::H, Key::D, Key::J, Key::R, Key::X] {
        assert!(helix_insert_keys::owns(key, Modifiers::CTRL), "{key:?} edits at the cursor");
    }
    assert!(helix_insert_keys::owns(Key::Backspace, Modifiers::ALT));
    assert!(helix_insert_keys::owns(Key::Delete, Modifiers::ALT));
    // `Ctrl-s` is the one chord that must stay the window's, and a bare backspace is typing.
    assert!(!helix_insert_keys::owns(Key::S, Modifiers::CTRL));
    assert!(!helix_insert_keys::owns(Key::Backspace, Modifiers::NONE));
}

#[test]
fn ownership_is_not_asked_when_helix_is_off() {
    let ctx = egui::Context::default();
    assert!(!super::owns(&ctx, Key::F), "the plain editor keeps its own Ctrl table");
}
