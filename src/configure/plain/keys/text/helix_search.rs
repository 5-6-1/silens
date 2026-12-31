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
use super::helix::{Helix, Range};
use crate::configure::plain::session::PlainSession;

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

impl State {
    /// Put `message` on the prompt row, or clear it when the message is empty.
    pub(crate) fn note(&mut self, message: String) {
        self.message = (!message.is_empty()).then_some(message);
    }
}

/// Put a line on the prompt row without a search behind it, the way hx answers a key it cannot
/// run. An empty message clears the row: a stale "nothing selected" over the next prompt would be
/// a lie.
pub(crate) fn set_message(session: &mut PlainSession, message: String) {
    session.search.note(message);
}

/// `Alt-*` and `*`: the search register becomes the text the selection covers, escaped so the
/// next `n` finds that text rather than a pattern. hx dedups the fragments and joins them with `|`.
///
/// `*` is `search_selection_detect_word_boundaries`, so a selection that begins at the start of a
/// word gets a `\b` in front and one that ends at the end of a word gets `\b` behind it — a
/// selection of `horse` searches `\bhorse\b` while one of `orse` searches `orse`, which is what
/// makes `*` find whole words only.
pub(crate) fn selection_regex(doc: &Doc, helix: &super::helix::Helix, boundaries: bool) -> String {
    let mut seen: Vec<String> = Vec::new();
    for range in std::iter::once(helix.range).chain(helix.others.iter().copied()) {
        let (from, to) = range.min_width_1(doc);
        let prefix = if boundaries && is_at_word_start(doc, from) { "\\b" } else { "" };
        let suffix = if boundaries && is_at_word_end(doc, to) { "\\b" } else { "" };
        let fragment = format!("{prefix}{}{suffix}", regex::escape(&doc.bytes_in(from, to)));
        if !seen.contains(&fragment) {
            seen.push(fragment);
        }
    }
    seen.join("|")
}

/// hx's `is_at_word_start`: a word character with a non-word one (or nothing) before it.
fn is_at_word_start(doc: &Doc, index: usize) -> bool {
    let text = doc.text();
    let Some(ch) = text[index.min(text.len())..].chars().next() else {
        return false;
    };
    if index == 0 {
        return super::helix_word::is_word(ch);
    }
    let previous = text[..index].chars().next_back().unwrap_or('\n');
    !super::helix_word::is_word(previous) && super::helix_word::is_word(ch)
}

/// hx's `is_at_word_end`: `index` is one past a word character and a non-word one follows.
fn is_at_word_end(doc: &Doc, index: usize) -> bool {
    let text = doc.text();
    if index == 0 || index >= text.len() {
        return false;
    }
    let Some(ch) = text[index..].chars().next() else {
        return false;
    };
    let previous = text[..index].chars().next_back().unwrap_or('\n');
    super::helix_word::is_word(previous) && !super::helix_word::is_word(ch)
}

/// The `Alt-*` and `*` steps: fill the search register and say so, the way hx puts
/// `register '/' set to '<pattern>'` on the status line. Returns whether it handled the step.
pub(crate) fn chord(
    session: &mut PlainSession, doc: &Doc, helix: &super::helix::Helix, step: super::helix::Step,
) -> bool {
    let boundaries = match step {
        super::helix::Step::SearchSelection => false,
        super::helix::Step::SearchSelectionWord => true,
        _ => return false,
    };
    let query = selection_regex(doc, helix, boundaries);
    session.search.search = Some(Search { query: query.clone(), forward: true });
    set_message(session, format!("register '/' set to '{query}'"));
    true
}

/// Where a compiled pattern lands from `range`, as `(from, to, wrapped)`.
///
/// This is hx's `search_impl`: the scan starts at the character after the selection's `to()` when
/// searching forward and at the character before its `from()` when searching backward, so the
/// match under the cursor is never the answer. With nothing ahead, a forward search wraps to the
/// first match in the document and a backward search to the last match after the cursor; a match
/// that ends at byte zero was never a real match and is dropped (hx does the same, because `^`
/// would otherwise report an empty hit at the very start).
fn scan(
    doc: &Doc, range: Range, regex: &regex::Regex, forward: bool,
) -> Option<(usize, usize, bool)> {
    let len = doc.len();
    let text = doc.bytes_in(0, len);
    let (from, to) = range.min_width_1(doc);
    let start = if forward { doc.next_char(to).min(len) } else { doc.prev_char(from).min(len) };
    let (hit, wrapped) = if forward {
        match regex.find(&text[start..]) {
            Some(found) => (Some((start + found.start(), start + found.end())), false),
            None => (regex.find(&text).map(|found| (found.start(), found.end())), true),
        }
    } else {
        match regex.find_iter(&text[..start]).last() {
            Some(found) => (Some((found.start(), found.end())), false),
            None => (
                regex
                    .find_iter(&text[start..])
                    .last()
                    .map(|found| (start + found.start(), start + found.end())),
                true,
            ),
        }
    };
    let (from, to) = hit?;
    (to != 0).then_some((from, to, wrapped))
}

/// Compile the query the way hx's prompt does — a pattern, smart case, multi-line — and find where
/// it lands. `Err` carries the message an uncompilable pattern puts on the prompt row.
pub(crate) fn target(
    doc: &Doc, range: Range, query: &str, forward: bool,
) -> Result<Option<(usize, usize, bool)>, String> {
    if query.is_empty() {
        return Ok(None);
    }
    let regex = super::helix_regex::compile(query)?;
    Ok(scan(doc, range, &regex, forward))
}

/// What Enter in the prompt landed on: the new range, and the message for the prompt row.
pub(crate) struct Landed {
    pub(crate) range: Range,
    pub(crate) message: Option<String>,
}

/// Run the prompt: `Ok(None)` when nothing matched, which leaves the range alone (hx shows no
/// message at all for a query that never matched), `Err` when the pattern does not compile.
pub(crate) fn submit(doc: &Doc, range: Range, prompt: &Prompt) -> Result<Option<Landed>, String> {
    let Some((from, to, wrapped)) = target(doc, range, &prompt.text, prompt.forward)? else {
        return Ok(None);
    };
    Ok(Some(Landed {
        range: Range::new(from, to),
        message: wrapped.then(|| "Wrapped around document".to_owned()),
    }))
}

/// Run one search and put its match on the document.
///
/// The match becomes the selection and the document's caret follows it, so the viewer draws the
/// block on the match's last character — where hx's status column reports it. A search is not an
/// edit, so this never marks the document dirty, and hx centres the page on the hit.
pub(crate) fn run(
    session: &mut PlainSession, doc: &mut Doc, helix: &mut Helix, text: &str, forward: bool,
) {
    let prompt = Prompt { forward, text: text.to_owned() };
    let landed = match submit(doc, helix.range, &prompt) {
        Ok(Some(landed)) => landed,
        // No match leaves the selection alone; a pattern that does not compile says why, as hx does.
        Ok(None) => return,
        Err(error) => {
            session.search.message = Some(error);
            return;
        }
    };
    helix.range = landed.range;
    super::helix_apply::sync(doc, landed.range);
    super::helix_centre::request(session);
    session.search.search = Some(Search { query: prompt.text, forward: prompt.forward });
    session.search.message = landed.message;
}

/// `n` in Select mode: hx's `extend_search_next` keeps the selections it has and pushes the next
/// match as one more, which is what makes `/bat` + `A-*` + `v n` cover every `bat` in the buffer
/// before a single `c` rewrites them all.
pub(crate) fn extend(
    session: &mut PlainSession, doc: &mut Doc, helix: &mut Helix, text: &str, forward: bool,
) {
    let prompt = Prompt { forward, text: text.to_owned() };
    let landed = match submit(doc, helix.range, &prompt) {
        Ok(Some(landed)) => landed,
        Ok(None) => return,
        Err(error) => {
            session.search.message = Some(error);
            return;
        }
    };
    helix.others.push(landed.range);
    // hx's `Selection::push` normalises, so a match that lands on a selection the set already holds
    // merges instead of becoming a second range over the same bytes.
    super::helix_multi::merge_overlapping(helix);
    super::helix_apply::sync(doc, helix.range);
    super::helix_centre::request(session);
    session.search.search = Some(Search { query: prompt.text, forward: prompt.forward });
    session.search.message = landed.message;
}

#[cfg(test)]
#[path = "helix_search_tests.rs"]
mod tests;
