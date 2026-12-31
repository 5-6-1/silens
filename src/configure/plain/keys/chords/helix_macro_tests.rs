//! The macro layer: `Q` records, `q` replays, and the register comes from `"`.
//!
//! hx's `record_macro` takes the register the `"` prefix picked (`cx.register.take()`) and falls
//! back to `@`; `replay_macro` does the same without taking. Every test here drives the same
//! `consume` the translator's character loop calls, passing the register that prefix picked.

use super::{consume, pending};
use crate::app::doc::Doc;
use crate::app::helix::Helix;
use crate::app::helix_register;

fn typed(
    session: &mut crate::configure::plain::session::PlainSession, doc: &mut Doc, helix: &mut Helix,
    picked: Option<char>, keys: &str,
) -> Vec<bool> {
    let mut registers = helix_register::read_state(session);
    let mut taken = Vec::new();
    for ch in keys.chars() {
        let used = consume(session, doc, helix, &mut registers, ch, picked);
        // The translator's own path, which `helix_run::keys` runs when the macro layer declines
        // the key.
        if !used && let Some(step) = helix.feed(crate::app::helix::Key::Char(ch)) {
            crate::app::helix_multi::apply(doc, step, helix, &[]);
        }
        taken.push(used);
    }
    helix_register::write_state(session, registers);
    taken
}

fn held(
    session: &mut crate::configure::plain::session::PlainSession, name: char, doc: &Doc,
    helix: &Helix,
) -> Option<String> {
    helix_register::read_state(session).read(name, doc, helix)
}

#[test]
fn a_bare_q_records_into_the_unnamed_register() {
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = Doc::new("one two three\n".to_owned());
    let mut helix = Helix::default();
    // `Q` starts at once: no name is asked for, the unnamed `@` is the default.
    typed(&mut session, &mut doc, &mut helix, None, "Q");
    assert_eq!(pending(&session).as_deref(), Some("recording @@"));
    typed(&mut session, &mut doc, &mut helix, None, "w");
    assert_eq!(doc.caret(), 4, "the recorded key also ran while recording");
    typed(&mut session, &mut doc, &mut helix, None, "Q");
    assert_eq!(pending(&session), None, "the recording is over");
    assert_eq!(held(&mut session, '@', &doc, &helix).as_deref(), Some("w"));
}

#[test]
fn the_quote_prefix_names_the_register() {
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = Doc::new("one two three\n".to_owned());
    let mut helix = Helix::default();
    // `"bQ` — the `"b` prefix picked the register, so the recording lands in `b`, not `@`.
    typed(&mut session, &mut doc, &mut helix, Some('b'), "QwQ");
    assert_eq!(held(&mut session, 'b', &doc, &helix).as_deref(), Some("w"));
    assert_eq!(held(&mut session, '@', &doc, &helix), None, "the unnamed register stayed empty");
}

#[test]
fn replaying_a_macro_runs_its_keys_again() {
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = Doc::new("one two three four\n".to_owned());
    let mut helix = Helix::default();
    typed(&mut session, &mut doc, &mut helix, None, "QwQ");
    assert_eq!(doc.caret(), 4);
    typed(&mut session, &mut doc, &mut helix, None, "q");
    assert_eq!(doc.caret(), 8, "`w` ran a second time");
}

#[test]
fn replaying_a_register_that_was_never_recorded_leaves_the_text_alone() {
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = Doc::new("one two three\n".to_owned());
    let mut helix = Helix::default();
    typed(&mut session, &mut doc, &mut helix, Some('b'), "q");
    assert_eq!(doc.caret(), 0, "nothing moved");
    assert_eq!(doc.bytes_in(0, doc.len()), "one two three\n");
}

#[test]
fn a_named_register_replays_its_own_recording() {
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = Doc::new("one two three four five\n".to_owned());
    let mut helix = Helix::default();
    typed(&mut session, &mut doc, &mut helix, Some('b'), "QwQ");
    assert_eq!(doc.caret(), 4);
    // A bare `q` reads `@`, which is empty here: only `"bq` finds the recording.
    typed(&mut session, &mut doc, &mut helix, None, "q");
    assert_eq!(doc.caret(), 4, "the unnamed register holds nothing");
    typed(&mut session, &mut doc, &mut helix, Some('b'), "q");
    assert_eq!(doc.caret(), 8);
}
