//! What a key on the page does to the file: one edit, one undo step, caret in bytes.

use super::typing::Action;

/// Turn a keyboard action at `cursor` into the edit it means, and move the cursor past it.
///
/// The edit travels to the shell as one range replacement, which is what makes typing on the page
/// the same thing as typing on the source side: one undo step, the same dirty marking, no copy of
/// the text kept anywhere but the file.
pub(crate) fn command(
    source: &str, cursor: &mut usize, action: Action,
) -> Option<crate::configure::Command> {
    let at = (*cursor).min(source.len());
    let edit =
        |span: std::ops::Range<usize>, text: String| crate::configure::Command::Edit { span, text };
    match action {
        Action::Nothing => None,
        Action::Insert(text) => {
            if text.is_empty() {
                return None;
            }
            *cursor = at + text.len();
            Some(edit(at..at, text))
        }
        Action::Backspace => {
            let from = previous(source, at);
            if from == at {
                return None;
            }
            *cursor = from;
            Some(edit(from..at, String::new()))
        }
        Action::Delete => {
            let to = next(source, at);
            if to == at {
                return None;
            }
            Some(edit(at..to, String::new()))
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
