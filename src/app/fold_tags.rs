//! Where a tag opened on this row closes: `<div>` … `</div>`.
//!
//! Markup has no braces and no indentation contract, so the two rules that carry the rest of
//! the languages fold nothing at all in an `.html` file. What it does have is a name on every
//! element, and a name is enough: read forward while the same name opens and closes.
//!
//! This is the same size of lie as the brace counter next door. A `<div>` inside a JavaScript
//! string in a `<script>` block counts as an opening tag, and a name that never closes offers
//! nothing rather than guessing. A wrong fold is undone with a click and never written down.

use super::doc::Doc;

/// The furthest a block may reach, matching the brace scan so one file cannot fold further
/// than another just because it is markup.
const CAP_ROWS: usize = 5_000;

/// Elements that never have a body, so they never open a fold.
const VOID: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

/// The row after the element opened on `row`, when folding it would hide anything.
pub(crate) fn tag_end(doc: &Doc, row: usize) -> Option<usize> {
    let header = doc.line_text(row);
    let name = opening_name(&header)?;
    if VOID.contains(&name.as_str()) || is_self_closing(&header, &name) {
        return None;
    }
    let mut depth = balance(&header, &name);
    if depth <= 0 {
        return None;
    }
    let last = doc.line_count().min(row.saturating_add(CAP_ROWS + 1));
    for line in row + 1..last {
        depth += balance(&doc.line_text(line), &name);
        if depth <= 0 {
            return Some(line + 1);
        }
    }
    None
}

/// The element name a line opens, if the line starts with an opening tag.
fn opening_name(text: &str) -> Option<String> {
    let trimmed = text.trim_start();
    let rest = trimmed.strip_prefix('<')?;
    // `</div>`, `<!doctype>`, `<?xml` and `<!--` are not openings.
    let first = rest.chars().next()?;
    if !first.is_ascii_alphabetic() {
        return None;
    }
    let name: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':'))
        .collect();
    (!name.is_empty()).then_some(name.to_ascii_lowercase())
}

/// Whether this line closes its own tag on the same line: `<br/>`, `<div class="a"/>`.
fn is_self_closing(text: &str, name: &str) -> bool {
    let Some(at) = find_tag(text, name) else {
        return false;
    };
    let after = &text[at..];
    let Some(close) = after.find('>') else {
        return false;
    };
    after[..close].trim_end().ends_with('/')
}

/// How much one line adds to the depth of `name`: openings minus closings.
///
/// An occurrence with no room after the name (`<divx`) is a different element, and a
/// self-closing one (`<img/>`) never opens anything, so both are skipped rather than counted.
/// How much one line adds to the depth of `name`: openings minus closings.
///
/// A quoted attribute value may hold markup (`title="</div>"`), so quotes are skipped; a
/// self-closing tag never opens, and a longer name (`<division`) is a different element.
fn balance(text: &str, name: &str) -> i64 {
    let bytes = text.as_bytes();
    let mut delta = 0i64;
    let mut at = 0usize;
    while at < bytes.len() {
        match bytes[at] {
            b'<' => {
                if text[at..].starts_with("<!--") {
                    match text[at..].find("-->") {
                        Some(end) => {
                            at += end + 3;
                            continue;
                        }
                        // The comment runs past this line; nothing after it is markup.
                        None => return delta,
                    }
                }
                let closing = bytes.get(at + 1) == Some(&b'/');
                let name_at = at + if closing { 2 } else { 1 };
                let same = text
                    .get(name_at..name_at + name.len())
                    .is_some_and(|found| found.eq_ignore_ascii_case(name))
                    && matches!(
                        bytes.get(name_at + name.len()).copied(),
                        None | Some(b' ') | Some(b'>') | Some(b'/') | Some(b'\t')
                    );
                let close_at = text[at..].find('>').map(|end| at + end);
                if same {
                    let self_closing =
                        close_at.is_some_and(|end| text[at..end].trim_end().ends_with('/'));
                    if closing {
                        delta -= 1;
                    } else if !self_closing {
                        delta += 1;
                    }
                }
                at = close_at.map_or(bytes.len(), |end| end + 1);
            }
            quote @ (b'"' | b'\'') => match text[at + 1..].find(quote as char) {
                Some(end) => at += end + 2,
                None => return delta,
            },
            _ => at += 1,
        }
    }
    delta
}

/// The byte offset of `<name` (or `</name`) in `text`, when it is that element and not a longer
/// name that merely starts the same way.
fn find_tag(text: &str, name: &str) -> Option<usize> {
    let needle = format!("<{name}");
    let mut from = 0;
    while let Some(found) = text[from..].find(&needle) {
        let at = from + found;
        let after = text.as_bytes().get(at + needle.len()).copied();
        if matches!(after, None | Some(b' ') | Some(b'>') | Some(b'/') | Some(b'\t')) {
            return Some(at);
        }
        from = at + needle.len();
    }
    None
}

#[cfg(test)]
#[path = "fold_tags_tests.rs"]
mod tests;
