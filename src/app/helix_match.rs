//! `m`: hx's match mode (`helix-term/src/keymap/default.rs`).
//!
//! hx's `m` is a prefix that waits for a verb, and `md`/`mr` wait a second (and third) time: `md`
//! takes the pair to delete, `mr` takes the pair and then the replacement. This module owns those
//! waits; the edits themselves live in `helix_surround` and `helix_pairs`.
//!
//! `mm` only matches when the cursor sits ON a bracket — hx's `find_matching_bracket_plaintext`
//! looks at the character under the cursor and nothing else. Measured on `(abc) def`: `llmmd`
//! deletes the `b`, `mmd` (cursor on `(`) deletes the `)`.
use super::doc::Doc;
use super::helix::{Helix, Mode, Range};
use super::helix_apply::sync;
use super::helix_pairs::matching;
use super::helix_surround::{add_to_each, delete, found, swap};

fn stage_id() -> egui::Id {
    egui::Id::unique("just-open/helix-match")
}

/// Which key the prefix is waiting for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// The verb: `s`, `d`, `r` or `m`.
    Verb,
    /// `ms`: the character to surround with.
    Add,
    /// `mi` / `ma`: the pair whose inside (or whole extent) the selection should become.
    TextObject { around: bool },
    /// `md` / `mr`: the pair to act on.
    Target { replace: bool },
    /// `mr`: the replacement, once the pair is known.
    New { open: usize, close: usize },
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
        Some(Stage::Add) => Some("ms"),
        Some(Stage::TextObject { around: false }) => Some("mi"),
        Some(Stage::TextObject { around: true }) => Some("ma"),
        Some(Stage::Target { replace: false }) => Some("md"),
        Some(Stage::Target { replace: true }) | Some(Stage::New { .. }) => Some("mr"),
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
            Stage::Verb => match key {
                's' => {
                    set_stage(ctx, Some(Stage::Add));
                    false
                }
                'm' => match matching(doc, state.range.cursor(doc)) {
                    Some(at) => {
                        state.range = Range::point(at);
                        sync(doc, state.range);
                        true
                    }
                    None => false,
                },
                'd' => {
                    set_stage(ctx, Some(Stage::Target { replace: false }));
                    false
                }
                'r' => {
                    set_stage(ctx, Some(Stage::Target { replace: true }));
                    false
                }
                'i' => {
                    set_stage(ctx, Some(Stage::TextObject { around: false }));
                    false
                }
                'a' => {
                    set_stage(ctx, Some(Stage::TextObject { around: true }));
                    false
                }
                _ => false,
            },
            Stage::TextObject { around } => {
                // hx's text objects take the bracket they name: `mi(` is the text inside the
                // parentheses around the cursor, `ma(` the parentheses themselves too.
                let Some((open, close)) = found(doc, state.range, Some(key)) else {
                    return Some(false);
                };
                let open_end = doc.next_char(open);
                state.range = if around {
                    Range::new(open, doc.next_char(close))
                } else {
                    Range::new(open_end, close)
                };
                sync(doc, state.range);
                true
            }
            Stage::Add => {
                add_to_each(doc, state, key);
                state.set_mode(Mode::Normal);
                sync(doc, state.range);
                true
            }
            Stage::Target { replace } => {
                // `m` picks the closest pair; any other key names the pair to look for.
                let ch = (key != 'm').then_some(key);
                match found(doc, state.range, ch) {
                    Some((open, close)) if replace => {
                        set_stage(ctx, Some(Stage::New { open, close }));
                        false
                    }
                    Some(_) => match delete(doc, state.range, ch) {
                        Some(range) => {
                            state.range = range;
                            sync(doc, state.range);
                            true
                        }
                        None => false,
                    },
                    None => false,
                }
            }
            Stage::New { open, close } => {
                state.range = swap(doc, open, close, key);
                sync(doc, state.range);
                true
            }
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
