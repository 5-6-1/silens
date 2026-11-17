//! `Ctrl-c` / `Alt-c`: hx's `toggle_comments` and `toggle_line_comments`.
//!
//! hx reads the tokens off the language configuration (`toggle_comments_impl`,
//! `helix-term/src/commands.rs:5169`) and then hands the work to `helix-core/src/comment.rs`.
//! This port has no language configuration, so a small table keyed by the file name supplies the
//! line token; a file whose extension is not in the table gets nothing and a sentence on the
//! prompt row.
//!
//! Faithful parts, transcribed from `comment.rs`:
//!
//! - the lines are each selection's `line_range` (from the `from` row through the `to` row), with
//!   hx's `min_next_line` clamp so overlapping selections do not repeat a line;
//! - a block counts as commented only when EVERY non-blank line carries the token at its first
//!   non-whitespace byte, so a half-commented block is commentated again;
//! - uncommenting takes the token plus one following space when every line had that space
//!   (`margin`), and the token alone otherwise;
//! - blank lines are left alone.
//!
//! The one deviation: hx's `Ctrl-c` picks block comments for languages whose configuration has
//! them, and line comments only when the language has nothing else. This table holds line tokens
//! only, so `Ctrl-c` and `Alt-c` coincide here — hx's own `toggle_comments` takes the same branch
//! when `block_tokens` is `None`.

use std::path::Path;

use super::doc::Doc;
use super::helix::{Helix, Range};

/// hx's `DEFAULT_COMMENT_TOKEN`, used when the file's extension is unknown.
const DEFAULT_TOKEN: &str = "#";

/// The line-comment token for a file, by extension.
fn token_for(path: Option<&Path>) -> Option<&'static str> {
    let extension = path?.extension()?.to_str()?.to_ascii_lowercase();
    Some(match extension.as_str() {
        "rs" | "c" | "h" | "cc" | "cpp" | "hpp" | "js" | "jsx" | "ts" | "tsx" | "go" | "java"
        | "kt" | "swift" | "css" | "scss" | "zig" | "dart" | "proto" => "//",
        "toml" | "sh" | "bash" | "zsh" | "py" | "yaml" | "yml" | "rb" | "pl" | "r" | "nix"
        | "tf" | "ini" | "conf" | "just" | "mk" => "#",
        "lua" | "sql" | "hs" | "elm" => "--",
        _ => DEFAULT_TOKEN,
    })
}

fn token_id() -> egui::Id {
    egui::Id::unique("just-open/helix-comment-token")
}

/// Publish the active tab's token so the translator, which only sees the document, can comment.
pub(crate) fn publish(ctx: &egui::Context, path: Option<&Path>) {
    let token = token_for(path);
    ctx.data_mut(|data| {
        if let Some(token) = token {
            data.insert_temp(token_id(), token);
        } else {
            data.remove_temp::<&'static str>(token_id());
        }
    });
}

fn token(ctx: &egui::Context) -> Option<&'static str> {
    ctx.data(|data| data.get_temp::<&'static str>(token_id()))
}

/// One edit: where, how many bytes it replaces, and what it puts there.
struct Edit {
    at: usize,
    remove: usize,
    insert: Option<String>,
}

/// Transcribe `comment::toggle_line_comments` over every range; `None` when nothing changed.
fn toggle_line(doc: &mut Doc, ranges: &[Range], token: &str) -> Option<Vec<Range>> {
    let mut lines: Vec<usize> = Vec::new();
    let mut next_line = 0;
    for range in ranges {
        // `Range::line_range`: a range that ends where a line starts belongs to the line before, so
        // the last line comes from the grapheme before `to` — `x` on one line covers one line.
        let last = if range.is_empty() { range.to() } else { doc.prev_char(range.to()) };
        let (start, end) = (doc.line_col(range.from()).0, doc.line_col(last).0);
        let start = start.max(next_line).min(doc.line_count());
        let end = (end + 1).min(doc.line_count());
        lines.extend(start..end);
        next_line = end;
    }

    // `comment::find_line_comment`: is the block commented, where does its text start, and was
    // every token followed by a space we may take back.
    let mut commented = true;
    let mut change: Vec<usize> = Vec::new();
    let mut margin_column = usize::MAX;
    let mut margin = 1;
    for &line in &lines {
        let start = doc.index_of(line, 0);
        let end = if line + 1 < doc.line_count() { doc.index_of(line + 1, 0) } else { doc.len() };
        let text = doc.bytes_in(start, end);
        let Some(indent) = first_non_whitespace(&text) else {
            continue;
        };
        margin_column = margin_column.min(indent);
        let fragment = &text[indent..(indent + token.len()).min(text.len())];
        if fragment != token {
            commented = false;
        }
        if text.as_bytes().get(indent + token.len()) != Some(&b' ') {
            margin = 0;
        }
        change.push(line);
    }
    if change.is_empty() || margin_column == usize::MAX {
        return None;
    }

    let mut edits: Vec<Edit> = change
        .iter()
        .map(|line| Edit {
            at: doc.index_of(*line, 0) + margin_column,
            remove: if commented { token.len() + margin } else { 0 },
            insert: (!commented).then(|| format!("{token} ")),
        })
        .collect();
    edits.sort_by_key(|edit| edit.at);

    // Apply from the end so an edit never moves the bytes the next one names.
    for edit in edits.iter().rev() {
        doc.replace_range(edit.at, edit.at + edit.remove, edit.insert.as_deref().unwrap_or(""));
    }

    let shift = |at: usize| {
        let mut delta: isize = 0;
        for edit in &edits {
            if edit.at <= at {
                delta += edit.insert.as_ref().map_or(0, |text| text.len()) as isize;
                delta -= edit.remove as isize;
            }
        }
        (at as isize + delta).max(0) as usize
    };
    Some(ranges.iter().map(|range| Range::new(shift(range.anchor), shift(range.head))).collect())
}

/// The byte offset of the first character that is not whitespace, line endings included —
/// hx's `first_non_whitespace_char`, which treats `\n` as whitespace, so a blank line has none.
fn first_non_whitespace(text: &str) -> Option<usize> {
    text.char_indices().find(|(_, ch)| !ch.is_whitespace()).map(|(at, _)| at)
}

/// `Ctrl-c` / `Alt-c`: comment out the lines the selections cover, or take the comments back.
pub(crate) fn keys(ctx: &egui::Context, doc: &mut Doc, helix: &mut Helix) -> bool {
    let Some(token) = token(ctx) else {
        super::helix_run::set_message(ctx, "no comment token for this file".to_owned());
        return false;
    };
    let mut ranges = Vec::with_capacity(helix.others.len() + 1);
    ranges.push(helix.range);
    ranges.extend(helix.others.iter().copied());
    let Some(mapped) = toggle_line(doc, &ranges, token) else {
        return false;
    };
    helix.range = mapped[0];
    helix.others = mapped[1..].to_vec();
    super::helix_apply::sync(doc, helix.range);
    true
}

#[cfg(test)]
#[path = "helix_comment_tests.rs"]
mod tests;
