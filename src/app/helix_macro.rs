//! Macros: `Q` records the keys that follow, `q` plays them back.
//!
//! hx 25.07.1 binds `"Q" => record_macro` and `"q" => replay_macro` (`helix-term/src/keymap/
//! default.rs:158-159`). `record_macro` (`helix-term/src/commands.rs:6555`) toggles: the first
//! press starts a recording in the picked register, the next one stores it, dropping the key that
//! ended it. `replay_macro` (`:6584`) reads the register (the unnamed `@` when no name was picked)
//! and feeds its keys back through the editor.
//!
//! This port records the characters the translator would see — text keys only. A chord pressed
//! during a recording is not written down, because replaying it would have to go through the
//! key-event path and hx's own recording keeps key names rather than events. Macros live in their
//! own table instead of in the registers, so a yank and a macro cannot fight over one name; the
//! prompt row says `record:` / `replay:` while a name is awaited and `recording @x` while it runs.

use std::collections::BTreeMap;

use super::doc::Doc;
use super::helix::{Helix, Key};
use super::helix_run::set_message;

/// Which name the last `Q` / `q` is waiting for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Wait {
    Record,
    Replay,
}

fn state_id() -> egui::Id {
    egui::Id::unique("just-open/helix-macros")
}

/// The recordings by name, plus whatever is being recorded right now.
#[derive(Clone, Default)]
pub(crate) struct Macros {
    slots: BTreeMap<char, String>,
    recording: Option<char>,
    keys: String,
    waiting: Option<Wait>,
}

fn read(ctx: &egui::Context) -> Macros {
    ctx.data(|data| data.get_temp::<Macros>(state_id()).unwrap_or_default())
}

fn write(ctx: &egui::Context, macros: Macros) {
    ctx.data_mut(|data| data.insert_temp(state_id(), macros));
}

/// What the prompt row should say while a name is awaited or a recording runs.
pub(crate) fn pending(ctx: &egui::Context) -> Option<String> {
    let macros = read(ctx);
    match macros.waiting {
        Some(Wait::Record) => Some("record:".to_owned()),
        Some(Wait::Replay) => Some("replay:".to_owned()),
        None => macros.recording.map(|name| format!("recording @{name}")),
    }
}

/// Play a recording back through the translator; `feed` then `apply` is the path a typed key
/// takes, so the replay moves the selections exactly as typing the keys would.
fn replay(doc: &mut Doc, helix: &mut Helix, keys: &str) {
    for ch in keys.chars() {
        if let Some(step) = helix.feed(Key::Char(ch)) {
            super::helix_multi::apply(doc, step, helix, &[]);
        }
    }
}

/// Take one typed character. Returns `true` when the macro layer consumed it.
pub(crate) fn consume(ctx: &egui::Context, doc: &mut Doc, helix: &mut Helix, ch: char) -> bool {
    let mut macros = read(ctx);
    let consumed = if let Some(wait) = macros.waiting.take() {
        match wait {
            Wait::Record => {
                macros.recording = Some(ch);
                macros.keys.clear();
                set_message(ctx, format!("recording @{ch}"));
            }
            Wait::Replay => match macros.slots.get(&ch).cloned() {
                Some(keys) => replay(doc, helix, &keys),
                None => set_message(ctx, format!("macro @{ch} is empty")),
            },
        }
        true
    } else if let Some(name) = macros.recording {
        match ch {
            // `Q` is hx's toggle: it ends the recording and stores what came before it.
            'Q' => {
                let keys = std::mem::take(&mut macros.keys);
                macros.recording = None;
                macros.slots.insert(name, keys);
                set_message(ctx, format!("macro @{name} recorded"));
                true
            }
            // A replay started from inside a recording is not written into it.
            'q' => {
                macros.waiting = Some(Wait::Replay);
                true
            }
            // A recorded key is also run, exactly as hx runs the keys it records.
            _ => {
                macros.keys.push(ch);
                write(ctx, macros);
                return false;
            }
        }
    } else if ch == 'Q' {
        macros.waiting = Some(Wait::Record);
        true
    } else if ch == 'q' {
        macros.waiting = Some(Wait::Replay);
        true
    } else {
        false
    };
    write(ctx, macros);
    consumed
}

#[cfg(test)]
#[path = "helix_macro_tests.rs"]
mod tests;
