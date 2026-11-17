//! hx's `/`, `?`, `n` and `N`: the prompt on the bottom row and the search that runs from it.
//!
//! Measured against hx 25.07.1 in a tmux pane of 100x20 (statusline row 19, prompt row 20), with
//! `d` afterwards to show exactly which bytes the match covered:
//!
//! | text | keys | status | after `d` |
//! |---|---|---|---|
//! | `one two one` | `/two` ⏎ | `1:7` | `one  one` |
//! | `one two one` | `/one` ⏎ | `1:11` | `one two ` |
//! | `one two one` | `llllllll` `/one` ⏎ | `1:3` | ` two one` |
//! | `one two one` | `?one` ⏎ | `1:11` | `one two ` |
//! | `one two one` | `/ONE` ⏎ | `1:1` | `ne two one` |
//! | `a b a b` | `/a` ⏎ `n` | `1:1` | ` b a b` |
//! | `a b a b` | `/a` ⏎ `N` | `1:1` | ` b a b` |
//!
//! Three things fall out of the table. A search never starts on the match the cursor already sits
//! on, so `/one` from the first `one` lands on the second; a search that runs off the end wraps,
//! and hx says "Wrapped around document" on the prompt row; and an uppercase letter in the query
//! makes the whole search case-sensitive (smart case). The match is the selection afterwards, with
//! the head past it, which is why `d` deletes the match and not one character.
use super::doc::Doc;
use super::helix::Range;

/// What has been typed into the `/` or `?` prompt, and which way Enter will search.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Prompt {
    pub(crate) forward: bool,
    pub(crate) text: String,
}

/// The search that ran last, so `n` can repeat it and `N` reverse it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Search {
    pub(crate) query: String,
    pub(crate) forward: bool,
}

/// The prompt, the last search, and the message that goes on the prompt row, kept together
/// because they share one line and one lifetime: any key that is not part of a prompt clears the
/// message.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct State {
    pub(crate) prompt: Option<Prompt>,
    pub(crate) search: Option<Search>,
    pub(crate) message: Option<String>,
}

/// hx's smart case: one uppercase letter in the query makes it case-sensitive.
pub(crate) fn smart_case(query: &str) -> bool {
    query.chars().any(char::is_uppercase)
}

/// Put a line on the prompt row without a search behind it, the way hx answers a key it cannot
/// run. An empty message clears the row: a stale "nothing selected" over the next prompt would be
/// a lie.
pub(crate) fn set_message(ctx: &egui::Context, message: String) {
    let mut state = super::helix_run::search_state(ctx);
    state.message = (!message.is_empty()).then_some(message);
    super::helix_run::set_search_state(ctx, state);
}

/// `Alt-*`: the search register becomes the text the selection covers, escaped so the next `n`
/// finds that text rather than a pattern. hx dedups the fragments and joins them with `|`.
pub(crate) fn selection_regex(doc: &Doc, helix: &super::helix::Helix) -> String {
    let mut seen: Vec<String> = Vec::new();
    for range in std::iter::once(helix.range).chain(helix.others.iter().copied()) {
        let (from, to) = range.min_width_1(doc);
        let fragment = regex::escape(&doc.bytes_in(from, to));
        if !seen.contains(&fragment) {
            seen.push(fragment);
        }
    }
    seen.join("|")
}

/// The `Alt-*` chord: fills the search register and says so, the way hx puts
/// `register '/' set to '<pattern>'` on the status line. Returns whether it handled the step.
pub(crate) fn chord(
    ctx: &egui::Context, doc: &Doc, helix: &super::helix::Helix, step: super::helix::Step,
) -> bool {
    if step != super::helix::Step::SearchSelection {
        return false;
    }
    let query = selection_regex(doc, helix);
    let mut state = super::helix_run::search_state(ctx);
    state.search = Some(Search { query: query.clone(), forward: true });
    super::helix_run::set_search_state(ctx, state);
    super::helix_run::set_message(ctx, format!("register '/' set to '{query}'"));
    true
}

/// Where `/` (or `?`) lands, as `(from, to, wrapped)`.
///
/// `pos` is the character the range sits on. A forward search takes the first match that starts
/// after it and a backward search the last one that ends before it, so the match under the cursor
/// is never the answer; when there is none the search wraps to the other end and says so.
pub(crate) fn target(
    doc: &Doc, range: Range, query: &str, forward: bool,
) -> Option<(usize, usize, bool)> {
    if query.is_empty() {
        return None;
    }
    let hits = doc.find(query, smart_case(query));
    let pos = range.cursor(doc);
    if forward {
        let hit = hits.iter().find(|(from, _)| *from > pos);
        if let Some((from, to)) = hit {
            return Some((*from, *to, false));
        }
        hits.first().map(|(from, to)| (*from, *to, true))
    } else {
        let hit = hits.iter().rev().find(|(_, to)| *to <= pos);
        if let Some((from, to)) = hit {
            return Some((*from, *to, false));
        }
        hits.last().map(|(from, to)| (*from, *to, true))
    }
}

/// What Enter in the prompt landed on: the new range, and the message for the prompt row.
pub(crate) struct Landed {
    pub(crate) range: Range,
    pub(crate) message: Option<String>,
}

/// Run the prompt: `None` when nothing matched, which leaves the range alone (hx shows no message
/// at all for a query that never matched).
pub(crate) fn submit(doc: &Doc, range: Range, prompt: &Prompt) -> Option<Landed> {
    let (from, to, wrapped) = target(doc, range, &prompt.text, prompt.forward)?;
    Some(Landed {
        range: Range::new(from, to),
        message: wrapped.then(|| "Wrapped around document".to_owned()),
    })
}

#[cfg(test)]
#[path = "helix_search_tests.rs"]
mod tests;
