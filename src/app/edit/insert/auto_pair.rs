//! Brackets that come in pairs, and the two keys that have to understand the pair.
//!
//! Typing `(` in most editors leaves you with `()` and the caret inside. Two things make that
//! pleasant rather than annoying: the closing bracket you type yourself must not double up, and
//! Backspace between an empty pair should take both. Both live here, as pure decisions over a
//! `Doc`, so the rules can be tested without a window.

use super::doc::Doc;
use crate::app::doc::TextEdit;

/// What a typed character should do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Plan {
    /// Insert this instead of the typed character, leaving the caret between the two.
    Pair(&'static str),
    /// The character is already there — step over it.
    Skip,
    /// Type it as typed.
    Leave,
}

/// The partner of an opening character, if it has one.
pub(crate) fn closing_for(open: char) -> Option<char> {
    match open {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        '"' => Some('"'),
        '\'' => Some('\''),
        '`' => Some('`'),
        _ => None,
    }
}

fn is_closer(ch: char) -> bool {
    matches!(ch, ')' | ']' | '}' | '"' | '\'' | '`')
}

fn char_before(doc: &Doc, at: usize) -> Option<char> {
    (at > 0).then(|| doc.slice(doc.prev_char(at), at).chars().next()).flatten()
}

fn char_at(doc: &Doc, at: usize) -> Option<char> {
    (at < doc.len()).then(|| doc.slice(at, doc.next_char(at)).chars().next()).flatten()
}

/// Decide what typing `text` should do here.
pub(crate) fn plan(doc: &Doc, text: &str) -> Plan {
    let Some(open) = single_char(text) else {
        return Plan::Leave;
    };
    // A selection is replaced by what is typed; wrapping it is a different gesture.
    if doc.selection().is_some() {
        return Plan::Leave;
    }
    let at = doc.caret();
    if let Some(close) = closing_for(open) {
        if open == close {
            // A quote typed in front of the same quote is the reader closing it: step over.
            if char_at(doc, at) == Some(open) {
                return Plan::Skip;
            }
            // Quotes pair only when they start a word: in "don't" the second quote must just be
            // a quote, and a quote before a letter is a character, not an opening.
            let before = char_before(doc, at);
            let starts_word = before.is_none_or(|ch| ch.is_whitespace() || is_closer(ch));
            let next = char_at(doc, at);
            let ends_word = next.is_none_or(|ch| ch.is_whitespace() || is_closer(ch));
            if !(starts_word && ends_word) {
                return Plan::Leave;
            }
        }
        // `(` before a word is often a function call being wrapped: it must not add a `)` the
        // reader did not ask for, and `((` must not become `(()`.
        if char_before(doc, at) == Some(open) {
            return Plan::Leave;
        }
        if let Some(next) = char_at(doc, at)
            && (next.is_alphanumeric() || next == open)
        {
            return Plan::Leave;
        }
        let pair = match open {
            '(' => "()",
            '[' => "[]",
            '{' => "{}",
            '"' => "\"\"",
            '\'' => "''",
            _ => "``",
        };
        return Plan::Pair(pair);
    }
    if is_closer(open) && char_at(doc, at) == Some(open) {
        return Plan::Skip;
    }
    Plan::Leave
}

fn single_char(text: &str) -> Option<char> {
    let mut chars = text.chars();
    let first = chars.next()?;
    chars.next().is_none().then_some(first)
}

/// Whether Backspace here sits inside an empty pair and should remove both halves.
pub(crate) fn deletes_pair(doc: &Doc) -> bool {
    if doc.selection().is_some() {
        return false;
    }
    let at = doc.caret();
    let Some(before) = char_before(doc, at) else {
        return false;
    };
    let Some(after) = char_at(doc, at) else {
        return false;
    };
    closing_for(before) == Some(after)
}

/// Type `text` with the pairing rules applied.
pub(crate) fn type_text(doc: &mut Doc, text: &str) {
    let range = doc.selection().unwrap_or((doc.caret(), doc.caret()));
    match plan(doc, text) {
        // The pair goes in whole and the caret steps back between the halves.
        Plan::Pair(pair) => {
            let _ = doc.commit_typing(TextEdit::new(range.0, range.1, pair));
            let inside = doc.caret().saturating_sub(pair.len() - text.len());
            doc.step_caret(inside, false);
        }
        // The closing bracket is already there: typing it is a step to the right.
        Plan::Skip => {
            let to = doc.next_char(range.1);
            doc.step_caret(to, false);
        }
        Plan::Leave => {
            let edit = TextEdit::new(range.0, range.1, text);
            let _ = if text.contains(['\n', '\r']) {
                doc.commit_structural(edit)
            } else {
                doc.commit_typing(edit)
            };
        }
    }
}

/// Backspace, taking both halves of an empty pair when the caret sits inside one.
///
/// Backspace alone only reaches left, so the right half takes Delete.
pub(crate) fn backspace(doc: &mut Doc) {
    if deletes_pair(doc) {
        let at = doc.caret();
        let _ = doc.commit_deleting(TextEdit::new(at.saturating_sub(1), at + 1, ""));
    } else {
        let (from, to) = doc.selection().unwrap_or_else(|| {
            let at = doc.caret();
            (doc.prev_char(at), at)
        });
        let _ = doc.commit_deleting(TextEdit::new(from, to, ""));
    }
}

#[cfg(test)]
#[path = "auto_pair_tests.rs"]
mod tests;
