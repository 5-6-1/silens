//! `s`: hx's `select_regex`, with a literal pattern.
//!
//! hx's `s` searches inside every selection (`%s` is how it is usually reached) and turns each
//! match into a selection of its own. This port has no regex engine and takes no new dependency, so
//! the pattern is a literal substring — the shape, one selection per match with the rest in
//! [`Helix::others`], is the same. One uppercase letter makes it case-sensitive, hx's smart case.
use super::doc::Doc;
use super::helix::{Helix, Range};
use egui::Id;

#[derive(Clone, Default)]
struct Prompt {
    text: String,
}

fn prompt_id() -> Id {
    Id::unique("just-open/helix-select")
}

fn read(ctx: &egui::Context) -> Option<Prompt> {
    ctx.data(|data| data.get_temp::<Prompt>(prompt_id()))
}

fn write(ctx: &egui::Context, prompt: Option<Prompt>) {
    ctx.data_mut(|data| {
        if let Some(prompt) = prompt {
            data.insert_temp(prompt_id(), prompt);
        } else {
            data.remove_temp::<Prompt>(prompt_id());
        }
    });
}

/// The line the prompt row shows while the pattern is being typed.
pub(crate) fn line(ctx: &egui::Context) -> Option<String> {
    read(ctx).map(|prompt| format!("select:{}", prompt.text))
}

/// `s` opens the prompt; once it is up it owns the keys until Enter or Escape.
pub(crate) fn keys(
    ctx: &egui::Context, doc: &mut Doc, state: &mut Helix, chars: &[char], enter: bool,
    backspace: bool, escape: bool,
) -> Option<bool> {
    if let Some(mut prompt) = read(ctx) {
        if escape {
            write(ctx, None);
            return Some(false);
        }
        for ch in chars {
            prompt.text.push(*ch);
        }
        if backspace {
            prompt.text.pop();
        }
        if enter {
            run(doc, state, &prompt.text);
            write(ctx, None);
            return Some(false);
        }
        write(ctx, Some(prompt));
        return Some(false);
    }
    if state.pending_text().is_none() && matches!(chars, ['s']) {
        write(ctx, Some(Prompt::default()));
        return Some(false);
    }
    None
}

/// Turns every literal match inside the selection into a selection.
fn run(doc: &mut Doc, state: &mut Helix, pattern: &str) {
    if pattern.is_empty() {
        return;
    }
    let (from, to) = state.range.min_width_1(doc);
    let text = doc.slice(from, to);
    let found = hits(&text, pattern);
    let Some((first, rest)) = found.split_first() else {
        return;
    };
    state.range = Range::new(from + first.0, from + first.1);
    state.others = rest.iter().map(|(a, b)| Range::new(from + a, from + b)).collect();
    super::helix_apply::sync(doc, state.range);
}

/// Byte spans of each match, left to right, never overlapping.
fn hits(text: &str, pattern: &str) -> Vec<(usize, usize)> {
    let needle: Vec<char> = pattern.chars().collect();
    let fold = !pattern.chars().any(char::is_uppercase);
    let hay: Vec<(usize, char)> = text.char_indices().collect();
    let mut found = Vec::new();
    let mut at = 0;
    while at + needle.len() <= hay.len() {
        let hit = needle.iter().enumerate().all(|(k, want)| {
            let have = hay[at + k].1;
            if fold { have.to_lowercase().eq(want.to_lowercase()) } else { have == *want }
        });
        if hit {
            let (start, last) = (hay[at].0, at + needle.len() - 1);
            found.push((start, hay[last].0 + hay[last].1.len_utf8()));
            at = last + 1;
        } else {
            at += 1;
        }
    }
    found
}

#[cfg(test)]
#[path = "helix_select_tests.rs"]
mod tests;
