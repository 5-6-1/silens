//! `s`, `S`, `K` and `A-K`: hx's selection prompts, on hx's regular expressions.
//!
//! hx's `s` (`select_regex`) searches inside every selection — `%s` is how it is usually reached —
//! and turns each match into a selection of its own. `S` (`split_selection`) cuts each selection
//! where a pattern matches, `K` (`keep_selections`) and `A-K` (`remove_selections`) run a pattern
//! over the selections themselves. The four share one prompt row and one pattern; the transforms
//! live in [`helix_regex`], the pattern is compiled there the way hx compiles it.
//!
//! hx re-runs the transform on every keystroke, so the selection follows the pattern as it is
//! typed, and Escape puts back the selection the prompt opened on. Both are done here through the
//! [`Prompt::snapshot`] hx keeps in `raw_regex_prompt`.
use super::doc::Doc;
use super::helix::{Helix, Range};
use crate::configure::plain::session::PlainSession;

/// The keys one frame collected, in the shape the prompts take them.
#[derive(Clone, Copy)]
pub(crate) struct Keys<'a> {
    pub(crate) chars: &'a [char],
    pub(crate) enter: bool,
    pub(crate) backspace: bool,
    pub(crate) escape: bool,
    /// `A-s`, hx's `split_selection_on_newline`: no prompt, split where the lines end.
    pub(crate) split_newline: bool,
}

/// What the prompt does with the pattern.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Select,
    Split,
    Keep,
    Remove,
}

#[derive(Clone, Default)]
pub(crate) struct Prompt {
    kind: Option<Kind>,
    text: String,
    /// The selection set the prompt opened on, put back when it is abandoned.
    snapshot: Option<(Range, Vec<Range>)>,
}

fn read(session: &PlainSession) -> Option<Prompt> {
    session.select_prompt.clone()
}

fn write(session: &mut PlainSession, prompt: Option<Prompt>) {
    session.select_prompt = prompt;
}

/// The line the prompt row shows while the pattern is being typed.
pub(crate) fn line(session: &PlainSession) -> Option<String> {
    read(session).map(|prompt| {
        let label = match prompt.kind {
            Some(Kind::Split) => "split:",
            Some(Kind::Keep) => "keep:",
            Some(Kind::Remove) => "remove:",
            Some(Kind::Select) | None => "select:",
        };
        format!("{label}{}", prompt.text)
    })
}

/// `s` / `S` / `K` / `A-K` / `A-s` open or drive the prompt; once it is up it owns the keys.
pub(crate) fn keys(
    session: &mut PlainSession, doc: &mut Doc, state: &mut Helix, keys: &Keys, remove: bool,
) -> Option<bool> {
    if let Some(mut prompt) = read(session) {
        if keys.escape {
            if let Some((range, others)) = prompt.snapshot.take() {
                set(doc, state, &[range]);
                state.others = others;
            }
            write(session, None);
            return Some(false);
        }
        let mut moved = false;
        for ch in keys.chars {
            prompt.text.push(*ch);
            moved = true;
        }
        if keys.backspace {
            prompt.text.pop();
            moved = true;
        }
        if moved && !prompt.text.is_empty() {
            apply(session, doc, state, prompt.kind, &prompt.text);
        }
        if keys.enter {
            // hx's `raw_regex_prompt` returns early on an empty pattern, so Enter confirms
            // whatever the selection already is.
            write(session, None);
            return Some(false);
        }
        write(session, Some(prompt));
        return Some(false);
    }
    if state.pending_text().is_some() {
        return None;
    }
    if keys.split_newline {
        let all = selections(state);
        let pieces = super::helix_regex::split_on_newline(doc, &all);
        set(doc, state, &pieces);
        return Some(false);
    }
    let kind = if remove {
        Kind::Remove
    } else if matches!(keys.chars, ['S']) {
        Kind::Split
    } else if matches!(keys.chars, ['K']) {
        Kind::Keep
    } else if matches!(keys.chars, ['s']) {
        Kind::Select
    } else {
        return None;
    };
    let snapshot = Some((state.range, state.others.clone()));
    write(session, Some(Prompt { kind: Some(kind), text: String::new(), snapshot }));
    Some(false)
}

/// Every selection, the primary first — hx's `Selection::iter`.
fn selections(state: &Helix) -> Vec<Range> {
    std::iter::once(state.range).chain(state.others.iter().copied()).collect()
}

/// Adopts `ranges` as the selection set, the first one primary.
fn set(doc: &mut Doc, state: &mut Helix, ranges: &[Range]) {
    let Some((first, rest)) = ranges.split_first() else {
        return;
    };
    state.range = *first;
    state.others = rest.to_vec();
    super::helix_apply::sync(doc, state.range);
}

/// Runs the prompt's transform for the pattern typed so far.
///
/// An invalid pattern puts the selection back and says why on the prompt row, which is hx's
/// `invalid-regex` popup in this port's one-row form.
fn apply(
    session: &mut PlainSession, doc: &mut Doc, state: &mut Helix, kind: Option<Kind>, pattern: &str,
) {
    let regex = match super::helix_regex::compile(pattern) {
        Ok(regex) => regex,
        Err(error) => {
            if let Some(prompt) = read(session)
                && let Some((range, others)) = prompt.snapshot
            {
                set(doc, state, &[range]);
                state.others = others;
            }
            super::helix_run::set_message(session, error);
            return;
        }
    };
    // Every keystroke searches the selections the prompt OPENED with (hx keeps that snapshot and
    // re-runs the regex on it), not the matches the previous keystroke left behind — searching
    // those would find nothing as soon as the pattern grew past one character.
    if let Some(prompt) = read(session)
        && let Some((range, others)) = prompt.snapshot.clone()
    {
        set(doc, state, &[range]);
        state.others = others;
    }
    let all = selections(state);
    let (result, empty) = match kind {
        Some(Kind::Split) => (Some(super::helix_regex::split_on_matches(doc, &all, &regex)), ""),
        Some(Kind::Keep) => (
            super::helix_regex::keep_or_remove(doc, &all, &regex, false),
            "no selections remaining",
        ),
        Some(Kind::Remove) => {
            (super::helix_regex::keep_or_remove(doc, &all, &regex, true), "no selections remaining")
        }
        Some(Kind::Select) | None => {
            (super::helix_regex::select_on_matches(doc, &all, &regex), "nothing selected")
        }
    };
    match result {
        Some(ranges) if !ranges.is_empty() => {
            set(doc, state, &ranges);
            super::helix_run::set_message(session, String::new());
        }
        _ => super::helix_run::set_message(session, empty.to_owned()),
    }
}

#[cfg(test)]
#[path = "helix_select_tests.rs"]
mod tests;
