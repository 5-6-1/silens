//! Match mode over the translator's own state: the prompt it holds, and where the pair lands.
use crate::app::doc::Doc;
use crate::app::helix::Helix;
use crate::app::helix_match::{keys, pending};

fn press(
    session: &mut crate::configure::plain::session::PlainSession, doc: &mut Doc, state: &mut Helix,
    typed: &str,
) -> Option<bool> {
    let chars: Vec<char> = typed.chars().collect();
    keys(session, doc, state, &chars, false)
}

/// `m` is held on the prompt row, `ms` after the verb, and the key after that closes the pair.
#[test]
fn the_prefix_is_shown_while_it_waits() {
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = Doc::new("abc\n".to_owned());
    let mut state = Helix::default();
    assert_eq!(press(&mut session, &mut doc, &mut state, "m"), Some(false));
    assert_eq!(pending(&session), Some("m"));
    assert_eq!(press(&mut session, &mut doc, &mut state, "s"), Some(false));
    assert_eq!(pending(&session), Some("ms"));
    assert_eq!(press(&mut session, &mut doc, &mut state, "("), Some(true));
    assert_eq!(doc.slice(0, doc.len()), "(a)bc\n");
    assert_eq!(pending(&session), None);
}

/// A key that is not a verb closes the prefix and leaves the text alone.
#[test]
fn a_key_that_is_not_a_verb_closes_the_prefix() {
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = Doc::new("abc\n".to_owned());
    let mut state = Helix::default();
    press(&mut session, &mut doc, &mut state, "m");
    assert_eq!(press(&mut session, &mut doc, &mut state, "x"), Some(false));
    assert_eq!(doc.slice(0, doc.len()), "abc\n");
    assert_eq!(pending(&session), None);
}

/// `mm` puts the cursor on the bracket that closes the one under it.
#[test]
fn match_moves_to_the_partner_bracket() {
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = Doc::new("(abc) def\n".to_owned());
    let mut state = Helix::default();
    press(&mut session, &mut doc, &mut state, "m");
    assert_eq!(press(&mut session, &mut doc, &mut state, "m"), Some(true));
    assert_eq!(state.range.cursor(&doc), 4);
    assert_eq!(pending(&session), None);
}

/// `md m` deletes the closest pair around the cursor; hx leaves the cursor where `(` was.
#[test]
fn surround_delete_takes_the_closest_pair() {
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = Doc::new("(abc) def\n".to_owned());
    let mut state = Helix::default();
    state.range = crate::app::helix::Range::point(2);
    press(&mut session, &mut doc, &mut state, "m");
    assert_eq!(press(&mut session, &mut doc, &mut state, "d"), Some(false));
    assert_eq!(pending(&session), Some("md"));
    assert_eq!(press(&mut session, &mut doc, &mut state, "m"), Some(true));
    assert_eq!(doc.slice(0, doc.len()), "abc def\n");
    assert_eq!(state.range.cursor(&doc), 0);
}

/// `mr` asks for the pair and then for its replacement.
#[test]
fn surround_replace_swaps_the_pair() {
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = Doc::new("(abc) def\n".to_owned());
    let mut state = Helix::default();
    state.range = crate::app::helix::Range::point(2);
    press(&mut session, &mut doc, &mut state, "m");
    assert_eq!(press(&mut session, &mut doc, &mut state, "r"), Some(false));
    assert_eq!(press(&mut session, &mut doc, &mut state, "m"), Some(false));
    assert_eq!(pending(&session), Some("mr"));
    assert_eq!(press(&mut session, &mut doc, &mut state, "["), Some(true));
    assert_eq!(doc.slice(0, doc.len()), "[abc] def\n");
}

/// A pair that is not there leaves the text alone and closes the wait.
#[test]
fn surround_delete_without_a_pair_does_nothing() {
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = Doc::new("abc def\n".to_owned());
    let mut state = Helix::default();
    press(&mut session, &mut doc, &mut state, "m");
    press(&mut session, &mut doc, &mut state, "d");
    assert_eq!(press(&mut session, &mut doc, &mut state, "m"), Some(false));
    assert_eq!(doc.slice(0, doc.len()), "abc def\n");
    assert_eq!(pending(&session), None);
}

/// Escape cancels the wait without editing.
#[test]
fn escape_cancels_match_mode() {
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = Doc::new("abc\n".to_owned());
    let mut state = Helix::default();
    press(&mut session, &mut doc, &mut state, "m");
    press(&mut session, &mut doc, &mut state, "s");
    assert_eq!(keys(&mut session, &mut doc, &mut state, &[], true), Some(false));
    assert_eq!(doc.slice(0, doc.len()), "abc\n");
    assert_eq!(pending(&session), None);
}

/// The prefix only starts on a lone `m`: a `d` in front of the translator never reaches it.
#[test]
fn another_key_keeps_the_keys() {
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = Doc::new("abc\n".to_owned());
    let mut state = Helix::default();
    assert_eq!(press(&mut session, &mut doc, &mut state, "d"), None);
    assert_eq!(pending(&session), None);
}
