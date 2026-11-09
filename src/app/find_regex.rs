//! Regular-expression search, and the query history the ↑/↓ keys walk.
//!
//! A regex search runs over a prefix of the document rather than streaming: the engine needs the
//! whole slice to find matches that span a window edge, and a compiled pattern over 32 MB takes a
//! few tens of milliseconds — inside the debounce, and far simpler than teaching the streaming
//! scanners about spans.

use crate::app::doc::Doc;

/// Every match of a regular expression in the first `budget` bytes of `doc`.
///
/// An invalid pattern returns the compile error, which the bar shows instead of pretending the
/// file has no matches.
pub(crate) fn matches(
    doc: &Doc, pattern: &str, case: bool, budget: usize,
) -> Result<Vec<(usize, usize)>, String> {
    if pattern.is_empty() {
        return Ok(Vec::new());
    }
    let source = format!("{}{pattern}", if case { "" } else { "(?i)" });
    let compiled = regex::Regex::new(&source).map_err(|error| error.to_string())?;
    let text = doc.bytes_in(0, budget.min(doc.len()));
    Ok(compiled.find_iter(&text).map(|found| (found.start(), found.end())).collect())
}

/// Push `query` onto the history, newest last, without duplicates next to each other.
pub(crate) fn remember(history: &mut Vec<String>, query: &str) {
    let query = query.trim();
    if query.is_empty() || history.last().is_some_and(|last| last == query) {
        return;
    }
    history.push(query.to_owned());
    // A hundred queries is more than anyone scrolls back through, and keeps the bar's memory tiny.
    if history.len() > 100 {
        history.remove(0);
    }
}

/// The query `step` places away from `at` in the history, newest first, wrapping at the ends.
pub(crate) fn walk(history: &[String], at: Option<usize>, step: isize) -> Option<(usize, String)> {
    if history.is_empty() {
        return None;
    }
    let last = history.len() - 1;
    let index = match (at, step) {
        (None, step) if step < 0 => last,
        (None, _) => return None,
        (Some(at), step) => {
            let moved = at as isize + step;
            if moved < 0 || moved > last as isize {
                return None;
            }
            moved as usize
        }
    };
    Some((index, history[index].clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(text: &str) -> Doc {
        Doc::new(text.to_owned())
    }

    #[test]
    fn a_pattern_finds_every_match_with_its_range() {
        let doc = doc("let x = 1;\nlet y = 22;\n");
        let hits = matches(&doc, r"let \w+", true, usize::MAX).expect("compiles");
        assert_eq!(hits.len(), 2);
        assert_eq!(&doc.slice(hits[0].0, hits[0].1), "let x");
        assert_eq!(&doc.slice(hits[1].0, hits[1].1), "let y");
    }

    #[test]
    fn case_insensitivity_is_a_flag_not_a_rewrite() {
        let doc = doc("Alpha alpha\n");
        assert_eq!(matches(&doc, "alpha", true, usize::MAX).expect("ok").len(), 1);
        assert_eq!(matches(&doc, "alpha", false, usize::MAX).expect("ok").len(), 2);
    }

    #[test]
    fn a_broken_pattern_reports_why() {
        let doc = doc("anything\n");
        let error = matches(&doc, "(", true, usize::MAX).expect_err("must not compile");
        assert!(error.contains("unclosed") || error.contains("group"), "{error}");
    }

    #[test]
    fn the_history_skips_a_repeat_and_walks_backwards() {
        let mut history = Vec::new();
        remember(&mut history, "one");
        remember(&mut history, "one");
        remember(&mut history, "two");
        assert_eq!(history, vec!["one", "two"]);
        assert_eq!(walk(&history, None, -1), Some((1, "two".to_owned())));
        assert_eq!(walk(&history, Some(1), -1), Some((0, "one".to_owned())));
        assert_eq!(walk(&history, Some(0), -1), None, "no older entry");
        assert_eq!(walk(&history, Some(0), 1), Some((1, "two".to_owned())));
    }
}
