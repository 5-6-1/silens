//! Regular-expression search, and the query history the ↑/↓ keys walk.
//!
//! A regex needs one contiguous slice — a match may span a window edge — so the search reads a
//! prefix while the reader types and the whole document on Enter. `Search::whole` says which of
//! the two happened, because silence about a limited search is a lie the reader cannot see.

use crate::app::doc::Doc;

/// Every match of a regular expression in the first `budget` bytes of `doc`.
///
/// An invalid pattern returns the compile error, which the bar shows instead of pretending the
/// file has no matches.
#[derive(Debug)]
pub(crate) struct Search {
    pub(crate) hits: Vec<(usize, usize)>,
    /// False when `budget` cut the search short, so the caller can say so.
    pub(crate) whole: bool,
}

pub(crate) fn matches(
    doc: &Doc, pattern: &str, case: bool, budget: usize,
) -> Result<Search, String> {
    if pattern.is_empty() {
        return Ok(Search { hits: Vec::new(), whole: true });
    }
    let source = format!("{}{pattern}", if case { "" } else { "(?i)" });
    let compiled = regex::Regex::new(&source).map_err(|error| error.to_string())?;
    let end = budget.min(doc.len());
    let text = doc.bytes_in(0, end);
    let hits = compiled.find_iter(&text).map(|found| (found.start(), found.end())).collect();
    Ok(Search { hits, whole: end >= doc.len() })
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
        let search = matches(&doc, r"let \w+", true, usize::MAX).expect("compiles");
        let hits = search.hits;
        assert_eq!(hits.len(), 2);
        assert_eq!(&doc.slice(hits[0].0, hits[0].1), "let x");
        assert_eq!(&doc.slice(hits[1].0, hits[1].1), "let y");
    }

    #[test]
    fn case_insensitivity_is_a_flag_not_a_rewrite() {
        let doc = doc("Alpha alpha\n");
        assert_eq!(matches(&doc, "alpha", true, usize::MAX).expect("ok").hits.len(), 1);
        assert_eq!(matches(&doc, "alpha", false, usize::MAX).expect("ok").hits.len(), 2);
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
    #[test]
    fn a_limited_search_says_so_and_a_whole_one_reaches_the_end() {
        // The complaint this pins: on a 40 MB file a match near the end looked like no match.
        let mut text = String::from("needle\n");
        while text.len() < 4096 {
            text.push_str("padding line\n");
        }
        text.push_str("needle at the end\n");
        let doc = doc(&text);
        let limited = matches(&doc, "needle", true, 1024).expect("ok");
        assert_eq!(limited.hits.len(), 1, "only the first needle fits in 1 KB");
        assert!(!limited.whole, "and the answer admits it did not cover the file");
        let all = matches(&doc, "needle", true, usize::MAX).expect("ok");
        assert_eq!(all.hits.len(), 2, "the second needle is at the end");
        assert!(all.whole);
        assert_eq!(doc.slice(all.hits[1].0, all.hits[1].1), "needle");
    }
}
