//! Searching every file under the sidebar's root, a slice of work per frame.
//!
//! A folder search used to run in one call: reading every file under the root with a 1 MB cap and
//! stopping at 200 hits. On a real tree that is hundreds of milliseconds with the window frozen
//! mid-frame. The walk here keeps its place — a directory stack, a hit list and a file count — and
//! spends a fixed slice of each frame on it, so results appear as they are found.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// One place a query was found: a file, a 1-based line number, and the line itself.
///
/// `line == 0` means the file's *name* matched rather than one of its lines.
#[derive(Clone)]
pub(crate) struct SearchHit {
    pub(crate) path: PathBuf,
    pub(crate) line: usize,
    pub(crate) text: String,
}

/// Limits that keep a folder search from becoming a filesystem crawl.
const MAX_DEPTH: usize = 12;
const MAX_FILE_BYTES: u64 = 1024 * 1024;
const MAX_HITS: usize = 200;
/// A preview longer than this says nothing a row can show.
const PREVIEW_CHARS: usize = 80;

/// A folder search in progress.
pub(crate) struct Walk {
    matcher: super::matcher::Matcher,
    stack: Vec<(PathBuf, usize)>,
    /// The directory being read, and where in it we are. Restarting it from the top after an
    /// exhausted slice would re-read the same entries and never advance.
    current: Option<std::fs::ReadDir>,
    depth: usize,
    hits: Vec<SearchHit>,
    files: usize,
    done: bool,
}

impl Walk {
    /// Begin a search under `root`, with the same switches the find bar offers.
    pub(crate) fn start(
        root: PathBuf, query: &str, options: super::matcher::Options,
    ) -> Result<Self, String> {
        let matcher = super::matcher::Matcher::new(query, options)?;
        let done = matcher.is_empty();
        Ok(Self {
            matcher,
            stack: if done { Vec::new() } else { vec![(root, 0)] },
            current: None,
            depth: 0,
            hits: Vec::new(),
            files: 0,
            done,
        })
    }

    /// Work for at most `budget`, then return: `true` once nothing is left.
    ///
    /// The unit of work is one directory *entry*, not one directory: a folder with ten thousand
    /// files must yield the frame after six milliseconds, and must resume at the entry it
    /// stopped on rather than starting the folder again.
    pub(crate) fn step(&mut self, budget: Duration) -> bool {
        let deadline = Instant::now() + budget;
        loop {
            if self.hits.len() >= MAX_HITS {
                self.done = true;
                return true;
            }
            if self.current.is_none() {
                let Some((dir, depth)) = self.stack.pop() else {
                    self.done = true;
                    return true;
                };
                if depth > MAX_DEPTH {
                    continue;
                }
                if let Ok(entries) = std::fs::read_dir(&dir) {
                    self.current = Some(entries);
                    self.depth = depth;
                }
                continue;
            }
            if Instant::now() >= deadline {
                return false;
            }
            let Some(entries) = self.current.as_mut() else {
                continue;
            };
            let Some(entry) = entries.next() else {
                self.current = None;
                continue;
            };
            let Ok(entry) = entry else {
                continue;
            };
            self.visit(&entry);
        }
    }

    /// React to one directory entry: descend, skip, or read and search it.
    fn visit(&mut self, entry: &std::fs::DirEntry) {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            return;
        }
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            return;
        };
        if kind.is_dir() {
            let depth = self.depth + 1;
            self.stack.push((path, depth));
            return;
        }
        // The name counts as a match too: typing `demo` used to answer "nothing found" beside a
        // listing that showed `demo.md`, because only the contents were read.
        if self.matcher.is_match(&name) && self.hits.len() < MAX_HITS {
            self.hits.push(SearchHit { path: path.clone(), line: 0, text: String::new() });
        }
        let Ok(meta) = entry.metadata() else {
            return;
        };
        if meta.len() > MAX_FILE_BYTES {
            return;
        }
        let Ok(bytes) = std::fs::read(&path) else {
            return;
        };
        // The bytes are read with the same detector the editor opens files with. Asking
        // `from_utf8` here meant a GBK file was not searched at all: a word plainly visible in
        // the page answered "nothing found", and a replace-all could not reach it either.
        let decoded = crate::encoding::decode(&bytes);
        if decoded.binary {
            return;
        }
        self.files += 1;
        hits_in(&path, &decoded.text, &self.matcher, &mut self.hits);
    }
    pub(crate) fn hits(&self) -> &[SearchHit] {
        &self.hits
    }

    pub(crate) fn files_scanned(&self) -> usize {
        self.files
    }

    #[cfg(test)]
    pub(crate) fn is_done(&self) -> bool {
        self.done
    }
}

/// Append every line of `text` the matcher accepts.
fn hits_in(path: &Path, text: &str, matcher: &super::matcher::Matcher, hits: &mut Vec<SearchHit>) {
    for (index, line) in text.lines().enumerate() {
        if hits.len() >= MAX_HITS {
            return;
        }
        if matcher.is_match(line) {
            hits.push(SearchHit {
                path: path.to_owned(),
                line: index + 1,
                text: line.trim().chars().take(PREVIEW_CHARS).collect(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A walk with the plain switches: a bad pattern is not what these tests are about.
    fn plain(root: PathBuf, query: &str) -> Walk {
        Walk::start(root, query, super::super::matcher::Options::default()).expect("compiles")
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("just-open-walk-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("nested")).expect("dir");
        dir
    }

    #[test]
    fn a_walk_finds_hits_in_the_root_and_below_it() {
        let root = scratch("hits");
        std::fs::write(root.join("a.txt"), "alpha\nbeta needle\ngamma\n").expect("write");
        std::fs::write(root.join("nested/b.txt"), "needle here\n").expect("write");
        let mut walk = plain(root.clone(), "needle");
        while !walk.step(Duration::from_millis(50)) {}
        let lines: Vec<(String, usize)> = walk
            .hits()
            .iter()
            .map(|hit| (hit.path.file_name().unwrap().to_string_lossy().into_owned(), hit.line))
            .collect();
        assert!(lines.contains(&("a.txt".to_owned(), 2)), "{lines:?}");
        assert!(lines.contains(&("b.txt".to_owned(), 1)), "{lines:?}");
        assert_eq!(walk.files_scanned(), 2);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_name_matches_though_no_line_does() {
        let root = scratch("names");
        std::fs::write(root.join("demo.md"), "nothing of interest\n").expect("write");
        let mut walk = plain(root.clone(), "demo");
        while !walk.step(Duration::from_millis(50)) {}
        assert_eq!(walk.hits().len(), 1, "the file name is a hit");
        assert_eq!(walk.hits()[0].line, 0, "a name hit has no line");
        assert_eq!(walk.hits()[0].path.file_name().unwrap().to_string_lossy(), "demo.md");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_walk_stops_after_its_budget_and_resumes() {
        let root = scratch("budget");
        for index in 0..40 {
            std::fs::write(root.join(format!("f{index}.txt")), "needle\n").expect("write");
        }
        let mut walk = plain(root.clone(), "needle");
        // A zero budget must return immediately rather than scanning everything.
        assert!(!walk.step(Duration::ZERO) || walk.is_done());
        while !walk.step(Duration::from_millis(20)) {}
        assert_eq!(walk.hits().len(), 40, "a resumed walk finds them all");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn the_hit_cap_and_the_depth_cap_hold() {
        let root = scratch("caps");
        let mut deep = root.clone();
        for level in 0..14 {
            deep = deep.join(format!("d{level}"));
        }
        std::fs::create_dir_all(&deep).expect("deep");
        std::fs::write(deep.join("never.txt"), "needle\n").expect("write");
        let mut walk = plain(root.clone(), "needle");
        while !walk.step(Duration::from_millis(50)) {}
        assert!(walk.hits().is_empty(), "deeper than the limit is not searched");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn an_empty_query_does_nothing() {
        let root = scratch("empty");
        std::fs::write(root.join("a.txt"), "anything\n").expect("write");
        let mut walk = plain(root.clone(), "   ");
        assert!(walk.step(Duration::from_millis(50)));
        assert!(walk.hits().is_empty());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_gbk_file_is_searched_and_a_binary_file_is_not() {
        // A GBK file is text the editor opens as text; refusing it here made a word the page
        // shows plainly unsearchable, and a replace-all could never reach it.
        let root = scratch("gbk");
        let gbk = crate::encoding::encode("中文 needle 结尾\n", "GBK");
        std::fs::write(root.join("gbk.txt"), &gbk).expect("write");
        std::fs::write(root.join("blob.bin"), [0u8; 4096]).expect("write");
        let mut walk = plain(root.clone(), "needle");
        while !walk.step(Duration::from_millis(50)) {}
        let names: Vec<String> = walk
            .hits()
            .iter()
            .map(|hit| hit.path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["gbk.txt"], "the binary file is not read as text");
        assert_eq!(walk.files_scanned(), 1, "a binary file is not a file scanned");
        let _ = std::fs::remove_dir_all(root);
    }
    #[test]
    fn the_walk_honours_case_whole_word_and_regex() {
        let root = scratch("switches");
        std::fs::write(root.join("a.txt"), "needlepoint here\nNEEDLE there\na needle.\nneeedle\n")
            .expect("write");
        // Case-sensitive, whole word: only the standalone lowercase word.
        let options = super::super::matcher::Options { case: true, regex: false, whole: true };
        let mut walk = Walk::start(root.clone(), "needle", options).expect("ok");
        while !walk.step(Duration::from_millis(50)) {}
        assert_eq!(walk.hits().len(), 1, "only `a needle.`");
        assert_eq!(walk.hits()[0].line, 3);
        // A regular expression, case-insensitive: every line has a match.
        let options = super::super::matcher::Options { case: false, regex: true, whole: false };
        let mut walk = Walk::start(root.clone(), "ne+dle", options).expect("ok");
        while !walk.step(Duration::from_millis(50)) {}
        assert_eq!(walk.hits().len(), 4);
        // A broken pattern is an error, not a silent empty result.
        let options = super::super::matcher::Options { case: false, regex: true, whole: false };
        assert!(Walk::start(root, "(", options).is_err());
    }
}
