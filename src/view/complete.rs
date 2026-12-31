//! Completion: the words this file already uses, the symbols its outline knows, and the
//! keywords of its language — offered right where the caret is.
//!
//! The first layer is deliberately local: no index, no language server, no project scan. A file's
//! own vocabulary plus its outline is most of what a reader typing in one file needs, and it
//! costs one bounded scan instead of a background service.
//!
//! Everything here works on byte offsets and character prefixes, because that is what the model
//! speaks: `start` is where the typed prefix begins, so accepting a candidate replaces exactly
//! those bytes and nothing else.

use crate::doc_model::doc::Doc;
use crate::i18n;

/// Candidates offered at most: a list longer than a screen is not a list any more.
pub(crate) const MAX_ITEMS: usize = 50;

/// A prefix shorter than this is not worth a popup.
pub(crate) const MIN_PREFIX: usize = 2;

/// How much of a document is scanned for words. A larger file contributes its beginning only:
/// the vocabulary of a file is settled long before this many characters.
const WORD_BUDGET: usize = 2 * 1024 * 1024;

/// Where a candidate came from, which decides its rank and its label.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum Kind {
    /// A symbol the outline lists: the most specific answer.
    Symbol,
    /// A word this document already contains.
    Word,
    /// A keyword of the language.
    Keyword,
}

impl Kind {
    pub(crate) fn label(self) -> String {
        match self {
            Self::Symbol => i18n::t("complete-symbol"),
            Self::Word => i18n::t("complete-word"),
            Self::Keyword => i18n::t("complete-keyword"),
        }
    }
}

/// One thing that could be typed next.
#[derive(Debug)]
pub(crate) struct Candidate {
    pub(crate) text: String,
    pub(crate) kind: Kind,
    /// How many times the document uses it; keywords carry zero.
    pub(crate) count: usize,
}

/// The popup and what it is offering.
#[derive(Default)]
pub(crate) struct Popup {
    pub(crate) open: bool,
    /// Where the typed prefix starts, in bytes.
    pub(crate) start: usize,
    pub(crate) prefix: String,
    pub(crate) items: Vec<Candidate>,
    pub(crate) selected: usize,
    /// Whether the reader asked for the list (Ctrl+Space) rather than typing to open it.
    pub(crate) asked: bool,
    /// Set by the action layer when the reader undid or redid. History is not typing, so
    /// the next frame closes the list instead of offering one: space then Ctrl+Z used to
    /// pop a word list out of nowhere.
    pub(crate) suppressed: bool,
}

impl Popup {
    pub(crate) fn close(&mut self) {
        if self.open {
            *self = Self::default();
        }
    }

    /// Close the local word list while a configured language service owns completion.
    pub(crate) fn yield_to_server(&mut self, lsp_owned: bool) {
        if lsp_owned {
            self.close();
        }
    }

    /// Move the highlight; the list wraps, because a list that stops at the end feels stuck.
    pub(crate) fn step(&mut self, delta: isize) {
        if self.items.is_empty() {
            return;
        }
        let len = self.items.len() as isize;
        let next = (self.selected as isize + delta).rem_euclid(len);
        self.selected = next as usize;
    }

    /// The candidate the highlight is on.
    pub(crate) fn chosen(&self) -> Option<&Candidate> {
        self.items.get(self.selected)
    }

    /// Whether the word under the caret still begins with what opened this list.
    ///
    /// The caret can move without the text changing — an arrow key, a click, a scroll — and the
    /// list has to go with it, or it sits there describing a word nobody is on any more.
    pub(crate) fn still_covers(&self, doc: &Doc) -> bool {
        match prefix_of(doc, doc.caret(), 1) {
            Some((_, typed)) => typed.to_lowercase().starts_with(&self.prefix.to_lowercase()),
            None => false,
        }
    }

    /// Replace the typed prefix with the highlighted candidate.
    pub(crate) fn accept(&mut self, doc: &mut Doc) -> bool {
        let Some(candidate) = self.chosen() else {
            return false;
        };
        let text = candidate.text.clone();
        let caret = doc.caret();
        // The word is measured again at the moment it is replaced, not when the list was drawn:
        // the list is a frame old, and an indent, an IME commit or a click can have moved the
        // text under it. Replacing the range remembered from last frame put "alpha" where
        // " alp" used to be, which is how "use std::fmt; alp" became "use std::falpha".
        let Some((start, typed)) = prefix_of(doc, caret, 1) else {
            self.close();
            return false;
        };
        if !typed.to_lowercase().starts_with(&self.prefix.to_lowercase()) {
            // Somebody typed past the list: it no longer describes this word.
            self.close();
            return false;
        }
        let _ = doc.commit_current(&[crate::text_edit::TextEdit::new(start, caret, text)]);
        self.close();
        true
    }
}

/// True for the characters an identifier is made of.
pub(crate) fn is_word_char(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

/// The word being typed, as `(start byte, prefix)`; `None` when the caret is not in a word or
/// the word is too short to be worth a list.
pub(crate) fn prefix_at(doc: &Doc, caret: usize) -> Option<(usize, String)> {
    prefix_of(doc, caret, MIN_PREFIX)
}

/// [`prefix_at`] with the caller's idea of "too short": the shortcut accepts one character,
/// typing does not.
fn prefix_of(doc: &Doc, caret: usize, least: usize) -> Option<(usize, String)> {
    let (row, column) = doc.line_col(caret);
    debug_assert!(column <= row_text(doc, row).chars().count());
    // Byte offsets, not the character column: slicing a CJK row at a character count lands
    // inside a glyph and the buffer refuses it.
    let row_start = doc.row_start(row);
    let head = doc.slice(row_start, caret);
    let mut start = head.len();
    let mut prefix = String::new();
    for character in head.chars().rev() {
        if !is_word_char(character) {
            break;
        }
        start -= character.len_utf8();
        prefix.insert(0, character);
    }
    if prefix.chars().count() < least {
        return None;
    }
    Some((row_start + start, prefix))
}

/// One row's text, without its line break.
fn row_text(doc: &Doc, row: usize) -> String {
    let start = doc.row_start(row);
    let end = if row + 1 < doc.line_count() { doc.index_of(row + 1, 0) } else { doc.len() };
    doc.slice(start, end).trim_end_matches(['\n', '\r']).to_owned()
}

/// The byte just past the identifier the caret sits in, so the scan can leave it out.
fn word_end(doc: &Doc, caret: usize) -> usize {
    let (row, _) = doc.line_col(caret);
    let end = if row + 1 < doc.line_count() { doc.index_of(row + 1, 0) } else { doc.len() };
    let tail = doc.slice(caret, end.max(caret));
    let mut end = caret;
    for character in tail.chars() {
        if !is_word_char(character) {
            break;
        }
        end += character.len_utf8();
    }
    end
}

/// Every identifier in the document, with how often it is used, minus the token that touches
/// `skip`.
///
/// The word the caret sits in is part of the document, so counting it here would offer the reader
/// the word they are typing right back at them — a file with one unique word would still pop a
/// list, and the entry grows with every keystroke.
///
/// Bounded twice: the scan stops after [`WORD_BUDGET`] characters, and only the beginning of the
/// document is read, so a big file costs a fixed amount rather than its whole size.
pub(crate) fn vocabulary_skipping(doc: &Doc, skip: std::ops::Range<usize>) -> Vec<(String, usize)> {
    let limit = doc.len().min(WORD_BUDGET);
    if limit == 0 {
        return Vec::new();
    }
    let text = doc.slice(0, limit);
    let mut counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let mut word = String::new();
    let mut word_start = 0;
    let mut at = 0;
    for character in text.chars().chain(std::iter::once(' ')) {
        if is_word_char(character) {
            if word.is_empty() {
                word_start = at;
            }
            word.push(character);
        } else {
            let touches = !skip.is_empty() && word_start <= skip.end && skip.start <= at;
            if !touches
                && word.chars().count() >= MIN_PREFIX
                && !word.starts_with(|character: char| character.is_ascii_digit())
            {
                *counts.entry(std::mem::take(&mut word)).or_default() += 1;
            }
            word.clear();
        }
        at += character.len_utf8();
    }
    let mut words: Vec<(String, usize)> = counts.into_iter().collect();
    // Most used first; the name breaks ties so the order does not move between frames.
    words.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    words
}

/// Fill the popup with everything that could follow the prefix at the caret.
///
/// `symbols` is the outline's list, which the tab already keeps. `keywords` is the language's
/// vocabulary, which does not depend on the file at all.
pub(crate) fn offer<'a>(
    popup: &mut Popup, doc: &Doc, symbols: impl Iterator<Item = &'a str>, keywords: &'static str,
    force: bool,
) {
    let caret = doc.caret();
    // The shortcut asks for a list even after one character; typing waits for two.
    let found = if force { prefix_of(doc, caret, 1) } else { prefix_at(doc, caret) };
    let Some((start, prefix)) = found else {
        popup.close();
        return;
    };
    let wanted = prefix.to_lowercase();
    let mut items: Vec<Candidate> = Vec::new();
    let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for symbol in symbols {
        if matches_prefix(symbol, &wanted) && seen.insert(symbol.to_owned()) {
            items.push(Candidate { text: symbol.to_owned(), kind: Kind::Symbol, count: 0 });
        }
    }
    // The token the caret sits in is the reader's own typing; offering it back is the "a unique
    // word still gets a list" report (m17676).
    let typing = start..word_end(doc, caret);
    for (word, count) in vocabulary_skipping(doc, typing) {
        if matches_prefix(&word, &wanted) && seen.insert(word.clone()) {
            items.push(Candidate { text: word, kind: Kind::Word, count });
        }
    }
    for keyword in keywords.split_whitespace() {
        if matches_prefix(keyword, &wanted) && seen.insert(keyword.to_owned()) {
            items.push(Candidate { text: keyword.to_owned(), kind: Kind::Keyword, count: 0 });
        }
    }
    // A symbol is the most specific answer, then the most used word, then a keyword; the name
    // breaks ties. An exact match is not offered: there is nothing left to type.
    items.retain(|item| item.text != prefix);
    items.sort_by(|left, right| {
        left.kind
            .cmp(&right.kind)
            .then_with(|| right.count.cmp(&left.count))
            .then_with(|| left.text.cmp(&right.text))
    });
    items.truncate(MAX_ITEMS);
    if items.is_empty() {
        popup.close();
        return;
    }
    popup.asked = force;
    // A list that opened by itself closes as soon as nothing matches; one the reader asked for
    // with the shortcut says so instead, which is the difference between "no" and "not yet".
    popup.open = true;
    popup.start = start;
    popup.prefix = prefix;
    popup.items = items;
    popup.selected = popup.selected.min(popup.items.len() - 1);
}

/// Case-insensitive prefix test, which is how identifiers are typed.
fn matches_prefix(candidate: &str, wanted: &str) -> bool {
    candidate.len() > wanted.len() && candidate.to_lowercase().starts_with(wanted)
}

#[cfg(test)]
#[path = "complete_tests.rs"]
mod tests;
