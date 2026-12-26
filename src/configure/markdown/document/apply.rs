//! What a key on the page does to the file: one edit, one undo step, caret in bytes.

use super::typing::Action;

/// Turn a keyboard action at `cursor` into the edit it means, and move the cursor past it.
///
/// The edit travels to the shell as one range replacement, which is what makes typing on the page
/// the same thing as typing on the source side: one undo step, the same dirty marking, no copy of
/// the text kept anywhere but the file. An empty `selection` is the caret, which is the ordinary
/// case; a non-empty one replaces or deletes the range it names.
pub(crate) fn command_in(
    source: &str, cursor: &mut usize, action: Action, selection: std::ops::Range<usize>,
) -> Option<crate::configure::Command> {
    let caret = (*cursor).min(source.len());
    let valid = selection.start <= selection.end
        && selection.end <= source.len()
        && source.is_char_boundary(selection.start)
        && source.is_char_boundary(selection.end);
    if !valid {
        return None;
    }
    let selected = (!selection.is_empty()).then_some(selection);
    let at = selected.as_ref().map_or(caret, |span| span.start);
    use crate::configure::EditRun;
    let edit = |span: std::ops::Range<usize>, text: String, run: EditRun| {
        crate::configure::Command::Edit { span, text, run }
    };
    match action {
        Action::Nothing => None,
        Action::Insert(text) => {
            if text.is_empty() {
                return None;
            }
            let span = selected.unwrap_or(at..at);
            *cursor = span.start + text.len();
            Some(edit(span, text, EditRun::Typing))
        }
        Action::Backspace => {
            if let Some(span) = selected {
                *cursor = span.start;
                return Some(edit(span, String::new(), EditRun::Deletion));
            }
            let from = previous(source, at);
            if from == at {
                return None;
            }
            *cursor = from;
            Some(edit(from..at, String::new(), EditRun::Deletion))
        }
        Action::Delete => {
            if let Some(span) = selected {
                *cursor = span.start;
                return Some(edit(span, String::new(), EditRun::Deletion));
            }
            let to = next(source, at);
            if to == at {
                return None;
            }
            Some(edit(at..to, String::new(), EditRun::Deletion))
        }
    }
}

/// The byte before `at`, on a character boundary.
fn previous(source: &str, at: usize) -> usize {
    source[..at].char_indices().last().map_or(at, |(index, _)| index)
}

/// The byte after `at`, on a character boundary.
fn next(source: &str, at: usize) -> usize {
    source[at..].chars().next().map_or(at, |ch| at + ch.len_utf8())
}

#[cfg(test)]
#[path = "apply_tests.rs"]
mod tests;
