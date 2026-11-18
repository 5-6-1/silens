//! Macros: `Q` records the keys that follow, `q` plays them back.
//!
//! hx 25.07.1 binds `"Q" => record_macro` and `"q" => replay_macro` (`helix-term/src/keymap/
//! default.rs:158-159`). `record_macro` (`helix-term/src/commands.rs:6555`) toggles: the first
//! press starts a recording in the picked register, the next one stores it, dropping the key that
//! ended it. `replay_macro` (`:6584`) reads the register (the unnamed `@` when no name was picked)
//! and feeds its keys back through the editor.
//!
//! This port records the keys the translator would see: text characters and `Escape`, which is
//! what ends an insert and therefore has to survive into the replay — without it the replay stays
//! in insert mode and the next line's text runs into the line above. Chords pressed during a
//! recording are not written down. Macros live in their own table instead of in the registers, so
//! a yank and a macro cannot fight over one name; the prompt row says `record:` / `replay:` while
//! a name is awaited and `recording @x` while it runs.

use std::collections::BTreeMap;

use super::doc::Doc;
use super::helix::{Helix, Key, Mode, Range};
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
    slots: BTreeMap<char, Vec<Key>>,
    recording: Option<char>,
    keys: Vec<Key>,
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
fn replay(doc: &mut Doc, helix: &mut Helix, keys: &[Key]) {
    for &key in keys {
        // Typing is not a step: in insert mode a character goes straight into the buffer, which is
        // what a recorded `c …` has to reproduce.
        if helix.mode == Mode::Insert
            && let Key::Char(ch) = key
        {
            let at = helix.range.to();
            let mut buf = [0u8; 4];
            doc.replace_range(at, at, ch.encode_utf8(&mut buf));
            helix.range = Range::point(at + ch.len_utf8());
            continue;
        }
        if let Some(step) = helix.feed(key) {
            super::helix_multi::apply(doc, step, helix, &[]);
        }
    }
}

/// Record the `Escape` that ends an insert, which is the only non-character key a macro keeps.
pub(crate) fn record_escape(ctx: &egui::Context) {
    let mut macros = read(ctx);
    if macros.recording.is_some() && macros.waiting.is_none() {
        macros.keys.push(Key::Escape);
        write(ctx, macros);
    }
}

/// Record text typed in insert mode. It does not pass through the translator — `viewer_input`
/// hands it straight to the buffer — so the recording picks it up here.
pub(crate) fn record_text(ctx: &egui::Context, text: &str) {
    let mut macros = read(ctx);
    if macros.recording.is_some() && macros.waiting.is_none() {
        macros.keys.extend(text.chars().map(Key::Char));
        write(ctx, macros);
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
                macros.keys.push(Key::Char(ch));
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
