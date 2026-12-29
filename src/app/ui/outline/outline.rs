//! A symbol outline: the function, type and heading lines of a file, found without a parser.
//!
//! A 500 MB source file can be read but not navigated, and a real grammar is a large dependency
//! this project does not want. What a reader actually needs is a short list — "where does `main`
//! start" — and a line scan answers that for the languages a plain-text viewer meets, at a cost of
//! one pass over the prefix. It is deliberately approximate: a mention inside a string or a comment
//! may appear in the list, which is far less annoying than a symbol that is missing.
//!
//! The scan is bounded twice — lines examined and entries kept — so a pathological file cannot make
//! it expensive, and it runs on a worker so the window never waits for it.

/// What kind of thing a line declares. Only the outline's grouping uses this.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    Fn,
    Type,
    Impl,
    Heading,
}

impl Kind {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Fn => "fn",
            Self::Type => "type",
            Self::Impl => "impl",
            Self::Heading => "heading",
        }
    }
}

/// One outline row: a 1-based line, the kind, and the trimmed line itself.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Entry {
    pub(crate) line: usize,
    pub(crate) kind: Kind,
    pub(crate) text: String,
}

/// Lines examined at most: enough for a big source file, small enough to stay instant.
const MAX_LINES: usize = 200_000;
/// Entries kept at most: a list longer than this is not an outline any more.
const MAX_ENTRIES: usize = 5_000;
/// The longest row text kept, so a one-line file does not store a megabyte per entry.
const MAX_TEXT: usize = 120;

/// Scan `text` for declarations and headings.
pub(crate) fn scan(text: &str) -> Vec<Entry> {
    scan_cancellable(text, &crate::app::job::Progress::new(0))
}

/// The same scan, stopping early once the job that started it has been dropped.
pub(crate) fn scan_cancellable(text: &str, progress: &crate::app::job::Progress) -> Vec<Entry> {
    let mut entries = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if index >= MAX_LINES || entries.len() >= MAX_ENTRIES {
            break;
        }
        if index % 256 == 0 && progress.cancelled() {
            break;
        }
        if let Some(kind) = classify(line) {
            let text: String = line.trim().chars().take(MAX_TEXT).collect();
            entries.push(Entry { line: index + 1, kind, text });
        }
    }
    entries
}

/// Decide whether a line declares something worth listing.
fn classify(line: &str) -> Option<Kind> {
    let trimmed = line.trim_start();
    if trimmed.is_empty() {
        return None;
    }
    // Markdown headings first: `#` at the start of a line is not a comment in any of the languages
    // below except shell, where a lone `#` line is a comment and a heading is not expected.
    if trimmed.starts_with('#') {
        let hashes = trimmed.chars().take_while(|character| *character == '#').count();
        if hashes <= 6 && trimmed.chars().nth(hashes) == Some(' ') {
            return Some(Kind::Heading);
        }
    }
    // A comment line is not a declaration, whatever follows it.
    if trimmed.starts_with("//") || trimmed.starts_with('*') {
        return None;
    }
    let mut words = trimmed.split_whitespace();
    let first = words.next()?;
    let keyword = match first {
        // Rust, Python, JS and friends put the keyword first.
        "fn" | "def" | "function" => Some(Kind::Fn),
        "struct" | "enum" | "trait" | "class" | "interface" | "type" | "mod" => Some(Kind::Type),
        "impl" => Some(Kind::Impl),
        _ => None,
    };
    if keyword.is_some() {
        return keyword;
    }
    // Visibility and modifiers come before the keyword in Rust, C# and Java.
    // Longest first: `pub` would swallow `pub(crate)` and leave "(crate)" as the next word.
    let rest = [
        "pub(crate)",
        "pub(super)",
        "pub",
        "async",
        "unsafe",
        "export",
        "default",
        "static",
        "final",
    ]
    .iter()
    .find(|prefix| trimmed.starts_with(*prefix))
    .map(|prefix| trimmed[prefix.len()..].trim_start())?;
    matches!(
        rest.split_whitespace().next()?,
        "fn" | "struct" | "enum" | "trait" | "class" | "interface" | "impl" | "mod" | "function"
    )
    .then(|| {
        if rest.starts_with("impl") {
            Kind::Impl
        } else if rest.starts_with("fn") || rest.starts_with("function") {
            Kind::Fn
        } else {
            Kind::Type
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_declarations_are_found_with_their_kinds() {
        let text = "fn main() {\n}\n\nimpl Doc {\n    pub(crate) fn line_col(&self) {}\n}\n\npub struct Tab {\n}\n";
        let entries = scan(text);
        let seen: Vec<(usize, Kind, &str)> =
            entries.iter().map(|entry| (entry.line, entry.kind, entry.text.as_str())).collect();
        assert_eq!(
            seen,
            vec![
                (1, Kind::Fn, "fn main() {"),
                (4, Kind::Impl, "impl Doc {"),
                (5, Kind::Fn, "pub(crate) fn line_col(&self) {}"),
                (8, Kind::Type, "pub struct Tab {"),
            ]
        );
    }

    #[test]
    fn python_and_markdown_are_covered_too() {
        let text = "class Engine:\n    def run(self):\n        pass\n# Title\n## Sub\n";
        let entries = scan(text);
        assert_eq!(entries.len(), 4, "{entries:?}");
        assert_eq!(entries[0].kind, Kind::Type);
        assert_eq!(entries[1].kind, Kind::Fn);
        assert_eq!(entries[2].kind, Kind::Heading);
        assert_eq!(entries[3].line, 5);
    }

    #[test]
    fn a_comment_or_a_hash_the_size_of_a_peg_is_not_a_heading() {
        // `#include` is not a heading; a line of hashes is not one either.
        assert_eq!(classify("// fn not_this()"), None);
        assert_eq!(classify("   * not this either"), None);
        assert_eq!(classify("#include <stdio.h>"), None);
        assert_eq!(classify("####### too many"), None);
        assert_eq!(classify("# okay"), Some(Kind::Heading));
    }

    #[test]
    fn the_scan_is_bounded_on_a_pathological_file() {
        // A million declaration lines must not become a million entries.
        let text = "fn f() {}\n".repeat(200_000);
        let started = std::time::Instant::now();
        let entries = scan(&text);
        assert_eq!(entries.len(), MAX_ENTRIES);
        assert!(started.elapsed().as_secs() < 5, "the scan must stay cheap");
    }
}
