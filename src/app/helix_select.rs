//! `s`, `K` and `A-K`: hx's selection prompts, with a literal pattern.
//!
//! hx's `s` searches inside every selection (`%s` is how it is usually reached) and turns each
//! match into a selection of its own. This port has no regex engine and takes no new dependency, so
//! the pattern is a literal substring — the shape, one selection per match with the rest in
//! [`Helix::others`], is the same. One uppercase letter makes it case-sensitive, hx's smart case.
//!
//! `K` (`keep_selections`) and `A-K` (`remove_selections`) run the same pattern over the selections
//! themselves: `K` keeps the ones whose text matches, `A-K` drops them.
use super::doc::Doc;
use super::helix::{Helix, Range};
use egui::Id;

/// The keys one frame collected, in the shape the prompts take them.
#[derive(Clone, Copy)]
pub(crate) struct Keys<'a> {
    pub(crate) chars: &'a [char],
    pub(crate) enter: bool,
    pub(crate) backspace: bool,
    pub(crate) escape: bool,
}

/// What the prompt does with the pattern once Enter arrives.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Select,
    Split,
    Keep,
    Remove,
}

#[derive(Clone, Default)]
struct Prompt {
    kind: Option<Kind>,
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
    read(ctx).map(|prompt| {
        let label = match prompt.kind {
            Some(Kind::Split) => "split:",
            Some(Kind::Keep) => "keep:",
            Some(Kind::Remove) => "remove:",
            Some(Kind::Select) | None => "select:",
        };
        format!("{label}{}", prompt.text)
    })
}

/// `s` / `K` / `A-K` open the prompt; once it is up it owns the keys until Enter or Escape.
pub(crate) fn keys(
    ctx: &egui::Context, doc: &mut Doc, state: &mut Helix, keys: &Keys, remove: bool,
) -> Option<bool> {
    if let Some(mut prompt) = read(ctx) {
        if keys.escape {
            write(ctx, None);
            return Some(false);
        }
        for ch in keys.chars {
            prompt.text.push(*ch);
        }
        if keys.backspace {
            prompt.text.pop();
        }
        if keys.enter {
            match prompt.kind {
                Some(Kind::Keep) => filter(ctx, doc, state, &prompt.text, true),
                Some(Kind::Remove) => filter(ctx, doc, state, &prompt.text, false),
                Some(Kind::Split) => split(doc, state, &prompt.text),
                _ => run(doc, state, &prompt.text),
            }
            write(ctx, None);
            return Some(false);
        }
        write(ctx, Some(prompt));
        return Some(false);
    }
    if state.pending_text().is_none() && (remove || matches!(keys.chars, ['s'] | ['S'] | ['K'])) {
        let kind = if remove {
            Kind::Remove
        } else if matches!(keys.chars, ['S']) {
            Kind::Split
        } else if matches!(keys.chars, ['K']) {
            Kind::Keep
        } else {
            Kind::Select
        };
        write(ctx, Some(Prompt { kind: Some(kind), text: String::new() }));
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

/// Splits every selection on the pattern — a newline when the pattern is empty, which is hx's
/// default. The pieces become selections and the separator itself is not part of any of them.
fn split(doc: &mut Doc, state: &mut Helix, pattern: &str) {
    let separator = if pattern.is_empty() { "\n" } else { pattern };
    let mut all: Vec<Range> =
        std::iter::once(state.range).chain(state.others.iter().copied()).collect();
    let mut pieces = Vec::new();
    for range in all.drain(..) {
        let (from, to) = range.min_width_1(doc);
        let text = doc.slice(from, to);
        let mut at = 0;
        for piece in text.split_inclusive(separator) {
            let len = piece.len() - if piece.ends_with(separator) { separator.len() } else { 0 };
            if len > 0 {
                pieces.push(Range::new(from + at, from + at + len));
            }
            at += piece.len();
        }
    }
    let Some((first, rest)) = pieces.split_first() else {
        return;
    };
    state.range = *first;
    state.others = rest.to_vec();
    super::helix_apply::sync(doc, state.range);
}

/// Keeps or drops the selections whose own text matches the pattern.
///
/// hx answers `no selections remaining` when nothing is left; here the primary selection stays
/// instead, because this editor always has one range.
fn filter(ctx: &egui::Context, doc: &mut Doc, state: &mut Helix, pattern: &str, keep: bool) {
    let mut all: Vec<Range> =
        std::iter::once(state.range).chain(state.others.iter().copied()).collect();
    all.retain(|range| {
        let (from, to) = range.min_width_1(doc);
        let hit = !pattern.is_empty() && !hits(&doc.slice(from, to), pattern).is_empty();
        hit == keep
    });
    if all.is_empty() {
        super::helix_run::set_message(ctx, "no selections remaining".to_owned());
        return;
    }
    state.range = all[0];
    state.others = all[1..].to_vec();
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
