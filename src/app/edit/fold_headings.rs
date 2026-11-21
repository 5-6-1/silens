//! Where a Markdown section ends: the next heading at the same level or above it.
//!
//! A document with headings is a tree, and the reader who collapses "## 配置" expects the whole
//! section to go, not the paragraph under it. Level decides it: `###` inside the section is
//! part of it, the next `##` or `#` starts the next one.
//!
//! Fenced code is skipped while looking, so a `# comment` inside a ```sh block is not mistaken
//! for the end of the section. The fence state is counted from the header down: a block that
//! was opened *above* the header is not known here, which is the one way this can be wrong.

use super::doc::Doc;

/// The furthest a section may reach, matching the other scans.
const CAP_ROWS: usize = 5_000;

/// The row after the section that `row` opens, when collapsing it would hide anything.
pub(crate) fn heading_end(doc: &Doc, row: usize) -> Option<usize> {
    let level = heading_level(&doc.line_text(row))?;
    let last = doc.line_count().min(row.saturating_add(CAP_ROWS + 1));
    let mut fence: Option<&'static str> = None;
    for line in row + 1..last {
        let text = doc.line_text(line);
        let trimmed = text.trim_start();
        match fence {
            Some(marker) => {
                if trimmed.starts_with(marker) {
                    fence = None;
                }
                continue;
            }
            None => {
                if let Some(marker) = fence_of(trimmed) {
                    fence = Some(marker);
                    continue;
                }
            }
        }
        if let Some(other) = heading_level(&text)
            && other <= level
        {
            return Some(line);
        }
    }
    (last > row + 1).then_some(last)
}

/// The fence marker a line opens with: ``` or ~~~.
fn fence_of(trimmed: &str) -> Option<&'static str> {
    if trimmed.starts_with("```") {
        Some("```")
    } else if trimmed.starts_with("~~~") {
        Some("~~~")
    } else {
        None
    }
}

/// The heading level of a line: how many `#` it starts with, when a space follows them.
///
/// A `#` with no space is not a heading in CommonMark, and seven of them are not either.
pub(crate) fn heading_level(text: &str) -> Option<usize> {
    let trimmed = text.trim_start();
    let hashes = trimmed.chars().take_while(|c| *c == '#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    match trimmed[hashes..].chars().next() {
        None => Some(hashes),
        Some(' ') | Some('\t') => Some(hashes),
        _ => None,
    }
}

#[cfg(test)]
#[path = "fold_headings_tests.rs"]
mod tests;
