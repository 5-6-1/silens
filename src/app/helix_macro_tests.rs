//! The macro layer: `Q` records, `q` replays.
//!
//! hx's toggle records the keys as key names and replays them through the editor's input; this
//! port records the characters the translator sees, which is why a recording only ever contains
//! text keys. Every test here drives the same `consume` the translator's character loop calls.

use super::{consume, pending};
use crate::app::doc::Doc;
use crate::app::helix::Helix;

fn typed(ctx: &egui::Context, doc: &mut Doc, helix: &mut Helix, keys: &str) -> Vec<bool> {
    keys.chars()
        .map(|ch| {
            let taken = consume(ctx, doc, helix, ch);
            // The translator's own path, which `helix_run::keys` runs when the macro layer
            // declines the key.
            if !taken && let Some(step) = helix.feed(crate::app::helix::Key::Char(ch)) {
                crate::app::helix_multi::apply(doc, step, helix, &[]);
            }
            taken
        })
        .collect()
}

#[test]
fn a_recording_starts_on_the_name_and_runs_until_the_next_big_q() {
    let ctx = egui::Context::default();
    let mut doc = Doc::new("one two three\n".to_owned());
    let mut helix = Helix::default();
    // `Q` waits for a name, `a` names the recording, `w` is recorded, `Q` stores it.
    assert!(typed(&ctx, &mut doc, &mut helix, "Q").contains(&true));
    assert_eq!(pending(&ctx).as_deref(), Some("record:"));
    typed(&ctx, &mut doc, &mut helix, "a");
    assert_eq!(pending(&ctx).as_deref(), Some("recording @a"));
    typed(&ctx, &mut doc, &mut helix, "w");
    assert_eq!(doc.caret(), 4, "the recorded key also ran while recording");
    typed(&ctx, &mut doc, &mut helix, "Q");
    assert_eq!(pending(&ctx), None, "the recording is over");
}

#[test]
fn replaying_a_macro_runs_its_keys_again() {
    let ctx = egui::Context::default();
    let mut doc = Doc::new("one two three\n".to_owned());
    let mut helix = Helix::default();
    typed(&ctx, &mut doc, &mut helix, "QawQ");
    assert_eq!(doc.caret(), 4);
    typed(&ctx, &mut doc, &mut helix, "qa");
    assert_eq!(doc.caret(), 8, "`w` ran a second time");
}

#[test]
fn replaying_a_name_that_was_never_recorded_leaves_the_text_alone() {
    let ctx = egui::Context::default();
    let mut doc = Doc::new("one two three\n".to_owned());
    let mut helix = Helix::default();
    typed(&ctx, &mut doc, &mut helix, "qb");
    assert_eq!(doc.caret(), 0, "nothing moved");
    assert_eq!(doc.bytes_in(0, doc.len()), "one two three\n");
}

#[test]
fn the_prompt_row_asks_for_a_name_on_a_bare_q() {
    let ctx = egui::Context::default();
    let mut doc = Doc::new("one\n".to_owned());
    let mut helix = Helix::default();
    typed(&ctx, &mut doc, &mut helix, "q");
    assert_eq!(pending(&ctx).as_deref(), Some("replay:"));
}
