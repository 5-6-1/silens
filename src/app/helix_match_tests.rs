//! Match mode over the translator's own state: the prompt it holds, and where the pair lands.
use crate::app::doc::Doc;
use crate::app::helix::Helix;
use crate::app::helix_match::{keys, pending};

fn press(ctx: &egui::Context, doc: &mut Doc, state: &mut Helix, typed: &str) -> Option<bool> {
    let chars: Vec<char> = typed.chars().collect();
    keys(ctx, doc, state, &chars, false)
}

/// `m` is held on the prompt row, `ms` after the verb, and the key after that closes the pair.
#[test]
fn the_prefix_is_shown_while_it_waits() {
    let ctx = egui::Context::default();
    let mut doc = Doc::new("abc\n".to_owned());
    let mut state = Helix::default();
    assert_eq!(press(&ctx, &mut doc, &mut state, "m"), Some(false));
    assert_eq!(pending(&ctx), Some("m"));
    assert_eq!(press(&ctx, &mut doc, &mut state, "s"), Some(false));
    assert_eq!(pending(&ctx), Some("ms"));
    assert_eq!(press(&ctx, &mut doc, &mut state, "("), Some(true));
    assert_eq!(doc.slice(0, doc.len()), "(a)bc\n");
    assert_eq!(pending(&ctx), None);
}

/// A key that is not a verb closes the prefix and leaves the text alone.
#[test]
fn a_key_that_is_not_a_verb_closes_the_prefix() {
    let ctx = egui::Context::default();
    let mut doc = Doc::new("abc\n".to_owned());
    let mut state = Helix::default();
    press(&ctx, &mut doc, &mut state, "m");
    assert_eq!(press(&ctx, &mut doc, &mut state, "d"), Some(false));
    assert_eq!(doc.slice(0, doc.len()), "abc\n");
    assert_eq!(pending(&ctx), None);
}

/// Escape cancels the wait without editing.
#[test]
fn escape_cancels_match_mode() {
    let ctx = egui::Context::default();
    let mut doc = Doc::new("abc\n".to_owned());
    let mut state = Helix::default();
    press(&ctx, &mut doc, &mut state, "m");
    press(&ctx, &mut doc, &mut state, "s");
    assert_eq!(keys(&ctx, &mut doc, &mut state, &[], true), Some(false));
    assert_eq!(doc.slice(0, doc.len()), "abc\n");
    assert_eq!(pending(&ctx), None);
}

/// The prefix only starts on a lone `m`: a `d` in front of the translator never reaches it.
#[test]
fn another_key_keeps_the_keys() {
    let ctx = egui::Context::default();
    let mut doc = Doc::new("abc\n".to_owned());
    let mut state = Helix::default();
    assert_eq!(press(&ctx, &mut doc, &mut state, "d"), None);
    assert_eq!(pending(&ctx), None);
}
