//! Replacing a query across the files a folder search found.
//!
//! The search itself is sliced across frames; the replacement is not, because it must either
//! happen or not happen, and a half-applied replace across twenty files is worse than a slow
//! click. What keeps it honest is the two phases: [`plan`] reads every matched file, works out
//! exactly how many places change and holds the new bytes in memory, and [`Plan::commit`] only
//! writes them once the reader has said yes. Nothing is written that was not counted first.

use std::path::{Path, PathBuf};

use crate::i18n;

/// At most this many files are rewritten in one go. A search stops at 200 hits, so this only
/// bites on a tree where the same word is everywhere — and then the count line says so.
const MAX_FILES: usize = 200;

/// One file the replacement would change: where, and how many places in it.
pub(crate) struct Change {
    pub(crate) path: PathBuf,
    pub(crate) count: usize,
}

/// A replacement worked out but not yet written.
pub(crate) struct Plan {
    changes: Vec<Change>,
    /// The bytes each file becomes, in the same order as `changes`.
    written: Vec<Vec<u8>>,
    /// Files deliberately left alone, with the reason the reader needs to hear.
    pub(crate) skipped: Vec<(PathBuf, String)>,
    /// The search found more files than one replace should touch.
    pub(crate) truncated: bool,
}

impl Plan {
    /// How many files would change.
    pub(crate) fn files(&self) -> usize {
        self.changes.len()
    }

    /// How many places would change, added up over the files.
    pub(crate) fn places(&self) -> usize {
        self.changes.iter().map(|change| change.count).sum()
    }

    /// Nothing to write: either no match, or every match sat in a file left alone.
    pub(crate) fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }

    /// The first few files, for a card that cannot list two hundred.
    pub(crate) fn sample(&self) -> Vec<(&Path, usize)> {
        self.changes.iter().take(4).map(|change| (change.path.as_path(), change.count)).collect()
    }

    /// Write every planned file. Returns the files written and the ones that refused.
    pub(crate) fn commit(self) -> (usize, Vec<(PathBuf, String)>) {
        let mut failures = Vec::new();
        let mut written = 0;
        for (change, bytes) in self.changes.into_iter().zip(self.written) {
            match std::fs::write(&change.path, &bytes) {
                Ok(()) => written += 1,
                Err(error) => failures.push((change.path, error.to_string())),
            }
        }
        (written, failures)
    }
}

/// Work out what replacing `matcher`'s matches with `with` would do to `paths`.
///
/// `busy` holds the paths that have unsaved edits in a tab: writing under a reader's uncommitted
/// text would lose either the edit or the replacement, so those files are named in `skipped`
/// rather than touched. Files are de-duplicated in the order given, so the card lists them in the
/// order the search found them.
pub(crate) fn plan(
    paths: &[PathBuf], matcher: &super::super::find::matcher::Matcher, with: &str,
    busy: &std::collections::HashSet<PathBuf>,
) -> Plan {
    let mut plan =
        Plan { changes: Vec::new(), written: Vec::new(), skipped: Vec::new(), truncated: false };
    let mut seen: std::collections::HashSet<&Path> = std::collections::HashSet::new();
    for path in paths {
        if !seen.insert(path.as_path()) {
            continue;
        }
        if busy.contains(path) {
            plan.skipped.push((path.clone(), i18n::t("skip-dirty")));
            continue;
        }
        let Ok(bytes) = std::fs::read(path) else {
            plan.skipped.push((path.clone(), i18n::t("skip-unreadable")));
            continue;
        };
        let decoded = crate::encoding::decode(&bytes);
        if decoded.binary {
            plan.skipped.push((path.clone(), i18n::t("skip-not-text")));
            continue;
        }
        let ranges = matcher.ranges(&decoded.text);
        if ranges.is_empty() {
            continue;
        }
        if plan.changes.len() >= MAX_FILES {
            plan.truncated = true;
            break;
        }
        let (text, count) = replace_spans(&decoded.text, &ranges, with);
        plan.changes.push(Change { path: path.clone(), count });
        plan.written.push(crate::encoding::encode(&text, decoded.label));
    }
    plan
}

/// Put `with` where each range is, and say how many places that was.
///
/// The ranges come from the matcher, which already refuses to split a character, so this is a
/// straight walk from the front — rebuilding the text once rather than replacing in place and
/// shifting every later offset.
pub(crate) fn replace_spans(text: &str, ranges: &[(usize, usize)], with: &str) -> (String, usize) {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for &(start, end) in ranges {
        if start < at || end > text.len() || start > end {
            continue;
        }
        out.push_str(&text[at..start]);
        out.push_str(with);
        at = end;
    }
    out.push_str(&text[at..]);
    (out, ranges.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::find::matcher::{Matcher, Options};

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("just-open-replace-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        dir
    }

    fn matcher(query: &str) -> Matcher {
        Matcher::new(query, Options::default()).expect("compiles")
    }

    #[test]
    fn a_plan_counts_every_place_and_writes_nothing_yet() {
        let dir = scratch("count");
        let file = dir.join("a.txt");
        std::fs::write(&file, "one two one\ntwo\n").expect("write");
        let plan = plan(std::slice::from_ref(&file), &matcher("two"), "2", &Default::default());
        assert_eq!(plan.files(), 1);
        assert_eq!(plan.places(), 2);
        assert_eq!(
            std::fs::read_to_string(&file).expect("read"),
            "one two one\ntwo\n",
            "untouched"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_commit_writes_the_counted_places_and_nothing_else() {
        let dir = scratch("commit");
        let file = dir.join("a.txt");
        std::fs::write(&file, "one two one\ntwo\n").expect("write");
        let plan = plan(std::slice::from_ref(&file), &matcher("two"), "2", &Default::default());
        let (written, failures) = plan.commit();
        assert_eq!((written, failures.len()), (1, 0));
        assert_eq!(std::fs::read_to_string(&file).expect("read"), "one 2 one\n2\n");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_same_file_listed_twice_is_one_change() {
        // The sidebar lists a file once per matching line; counting it twice would promise two
        // rewrites of one file.
        let dir = scratch("twice");
        let file = dir.join("a.txt");
        std::fs::write(&file, "x\ny\n").expect("write");
        let plan = plan(&[file.clone(), file.clone()], &matcher("x"), "z", &Default::default());
        assert_eq!(plan.files(), 1);
        assert_eq!(plan.places(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_file_with_unsaved_edits_is_named_and_left_alone() {
        let dir = scratch("busy");
        let file = dir.join("a.txt");
        std::fs::write(&file, "needle\n").expect("write");
        let busy: std::collections::HashSet<PathBuf> = [file.clone()].into_iter().collect();
        let plan = plan(std::slice::from_ref(&file), &matcher("needle"), "pin", &busy);
        assert!(plan.is_empty());
        assert_eq!(plan.skipped.len(), 1);
        assert_eq!(plan.skipped[0].1, i18n::t("skip-dirty"));
        assert_eq!(std::fs::read_to_string(&file).expect("read"), "needle\n");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_encoding_a_file_arrived_in_is_the_one_it_leaves_in() {
        let dir = scratch("encoding");
        let file = dir.join("gbk.txt");
        let gbk = crate::encoding::encode("中文 needle", "GBK");
        std::fs::write(&file, &gbk).expect("write");
        let plan =
            plan(std::slice::from_ref(&file), &matcher("needle"), "needle2", &Default::default());
        let (written, failures) = plan.commit();
        assert_eq!((written, failures.len()), (1, 0));
        let after = std::fs::read(&file).expect("read");
        let decoded = crate::encoding::decode(&after);
        assert_eq!(decoded.label, "GBK", "the file did not turn into UTF-8");
        assert_eq!(decoded.text, "中文 needle2");
        let _ = std::fs::remove_dir_all(dir);
    }
}
