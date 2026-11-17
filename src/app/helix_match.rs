//! `m`: hx's match mode (`helix-term/src/keymap/default.rs`), of which only `ms` is ported.
//!
//! hx's `m` is a prefix that waits for a verb (`ms` surround, `md` delete, `mr` replace, `mm`
//! matching pair), and the verb itself waits for one more key. This module owns that wait; the edit
//! the verb performs lives in `helix_surround`.
use super::doc::Doc;
use super::helix::{Helix, Mode};
use super::helix_apply::sync;
use super::helix_surround::add;

fn stage_id() -> egui::Id {
    egui::Id::unique("just-open/helix-match")
}

/// Which key the prefix is waiting for: the verb, then the character to surround with.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Verb,
    Pair,
}

fn stage(ctx: &egui::Context) -> Option<Stage> {
    ctx.data(|data| data.get_temp::<Stage>(stage_id()))
}

fn set_stage(ctx: &egui::Context, next: Option<Stage>) {
    match next {
        Some(stage) => {
            ctx.data_mut(|data| data.insert_temp(stage_id(), stage));
        }
        None => {
            ctx.data_mut(|data| data.remove::<Stage>(stage_id()));
        }
    }
}

/// The keys match mode is holding, for the prompt row.
pub(crate) fn pending(ctx: &egui::Context) -> Option<&'static str> {
    match stage(ctx) {
        Some(Stage::Verb) => Some("m"),
        Some(Stage::Pair) => Some("ms"),
        None => None,
    }
}

/// Take this frame's keys if match mode is up, or start it on a lone `m`. `None` means the keys
/// belong to someone else.
pub(crate) fn keys(
    ctx: &egui::Context, doc: &mut Doc, state: &mut Helix, chars: &[char], escape: bool,
) -> Option<bool> {
    if let Some(stage) = stage(ctx) {
        set_stage(ctx, None);
        if escape || chars.is_empty() {
            return Some(false);
        }
        let key = chars[0];
        return Some(match stage {
            // Every other verb is unported, so a key that is not `s` closes the prefix untouched.
            Stage::Verb if key == 's' => {
                set_stage(ctx, Some(Stage::Pair));
                false
            }
            Stage::Pair => {
                state.range = add(doc, state.range, key);
                state.set_mode(Mode::Normal);
                sync(doc, state.range);
                true
            }
            _ => false,
        });
    }
    if state.mode != Mode::Insert && state.pending_text().is_none() && chars == ['m'] {
        set_stage(ctx, Some(Stage::Verb));
        return Some(false);
    }
    None
}

#[cfg(test)]
#[path = "helix_match_tests.rs"]
mod tests;
