//! Where each file was left the last time it was on screen.
//!
//! A reader who comes back to a 900 000 line log wants the line they were reading, not line 1.
//! The place is the caret of the tab's last frame, stored one line per file under
//! `%APPDATA%\just-open\places.txt`. A file that was only scrolled keeps the top row it was
//! showing: a caret that never moved says nothing about where the reader's eyes were, and it
//! would send them back to the top of a file they had scrolled a long way down.
//!
//! The list is bounded, oldest first: remembering every file ever opened would turn a settings
//! directory into a log of everything the reader has looked at.

use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;

/// How many files are remembered.
const MAX: usize = 200;

/// A place in a file: the row and the character column, both from zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Caret {
    pub(crate) row: usize,
    pub(crate) column: usize,
}

impl Caret {
    /// A place that says nothing: the reader has not moved.
    pub(crate) fn is_start(&self) -> bool {
        self.row == 0 && self.column == 0
    }
}

/// One spelling of a path, so one file is one entry: the same file arrives as `C:\\a.txt` from
/// a dialog and `D:/a.txt` from a command line, and both spellings made two entries (#C21).
fn one_spelling(file: &str) -> String {
    #[cfg(windows)]
    {
        file.replace('/', "\\")
    }
    #[cfg(not(windows))]
    {
        file.to_owned()
    }
}

/// One remembered file: where it was left, which blocks were folded, and its path.
struct Remembered {
    file: String,
    caret: Caret,
    folds: Vec<(usize, usize)>,
}

/// Every remembered place, most recently used last.
#[derive(Default)]
pub(crate) struct Places {
    entries: VecDeque<Remembered>,
}

impl Places {
    /// Where the places live: next to the settings, under the same application directory.
    pub(crate) fn path() -> Option<PathBuf> {
        let settings = crate::settings::path()?;
        Some(settings.with_file_name("places.txt"))
    }

    pub(crate) fn load() -> Self {
        let Some(path) = Self::path() else {
            return Self::default();
        };
        let Ok(text) = fs::read_to_string(path) else {
            return Self::default();
        };
        Self::parse(&text)
    }

    pub(crate) fn save(&self) {
        let Some(path) = Self::path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(path, self.render());
    }

    /// The place remembered for a file, if the reader has been there before.
    pub(crate) fn get(&self, file: &str) -> Option<Caret> {
        let file = one_spelling(file);
        self.entries.iter().rev().find(|entry| entry.file == file).map(|entry| entry.caret)
    }

    /// The files most recently left, newest first.
    pub(crate) fn recent(&self, limit: usize) -> Vec<String> {
        self.entries.iter().rev().take(limit).map(|entry| entry.file.clone()).collect()
    }

    /// The blocks the reader had folded in a file, as `(start, end)` rows.
    pub(crate) fn folds(&self, file: &str) -> Vec<(usize, usize)> {
        let file = one_spelling(file);
        self.entries
            .iter()
            .rev()
            .find(|entry| entry.file == file)
            .map(|entry| entry.folds.clone())
            .unwrap_or_default()
    }

    /// Remember where a file was left and which blocks were folded, and move it to the front of
    /// forgetting.
    pub(crate) fn record(&mut self, file: &str, caret: Caret, folds: Vec<(usize, usize)>) {
        let file = one_spelling(file);
        self.entries.retain(|entry| entry.file != file);
        self.entries.push_back(Remembered { file, caret, folds });
        while self.entries.len() > MAX {
            self.entries.pop_front();
        }
    }

    fn parse(text: &str) -> Self {
        let mut places = Self::default();
        for line in text.lines() {
            // `row TAB column TAB folds TAB path`: the path goes last, so a path is never split.
            // An older file has three columns (`row TAB column TAB path`); the fourth one being
            // absent is what tells the two shapes apart.
            let mut parts = line.splitn(4, '\t');
            let (Some(row), Some(column), Some(third)) = (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            let (folds, file) = match parts.next() {
                Some(file) => (parse_folds(third), file),
                None => (Vec::new(), third),
            };
            let (Ok(row), Ok(column)) = (row.parse(), column.parse()) else {
                continue;
            };
            if file.is_empty() {
                continue;
            }
            places.record(file, Caret { row, column }, folds);
        }
        places
    }

    fn render(&self) -> String {
        let mut text = String::new();
        for entry in &self.entries {
            // `0 TAB 0` with nothing folded says nothing: the reader had not moved (#C21).
            if entry.caret.is_start() && entry.folds.is_empty() {
                continue;
            }
            let folds = entry
                .folds
                .iter()
                .map(|(start, end)| format!("{start}-{end}"))
                .collect::<Vec<_>>()
                .join(",");
            let (row, column) = (entry.caret.row, entry.caret.column);
            text.push_str(&format!("{row}\t{column}\t{folds}\t{}\n", entry.file));
        }
        text
    }
}

impl crate::App {
    /// Ask a tab to land where the reader left that file.
    ///
    /// The request survives until the viewer has a model to place: opening a configuration
    /// rebuilds the document, so this is set after the configuration is chosen and read on the
    /// first frame that has something to put a caret in.
    pub(crate) fn land_where_left(&mut self, index: usize) {
        let Some(doc) = self.tabs.get(index) else {
            return;
        };
        let crate::Source::Direct(path) = doc.source() else {
            return;
        };
        let file = path.to_string_lossy().into_owned();
        let Some(place) = self.places.get(&file) else {
            return;
        };
        if place.is_start() {
            return;
        }
        let folds = self.places.folds(&file);
        if let Some(state) = self.state.get_mut(index) {
            state.view.keep_caret = Some((place.row, place.column));
            if !folds.is_empty() {
                state.view.folds_wanted = Some(folds);
            }
        }
    }

    /// Remember where every open file was left, so the next open lands there.
    ///
    /// Called from `persist`, which already runs on every change that matters (a close, a
    /// quit, a configuration switch), so there is one place the places are written.
    pub(crate) fn remember_places(&mut self) {
        for index in 0..self.tabs.len() {
            self.remember_place(index);
        }
        self.places.save();
    }

    /// Remember where one open file was left.
    pub(crate) fn remember_place(&mut self, index: usize) {
        let Some(doc) = self.tabs.get(index) else {
            return;
        };
        let crate::Source::Direct(path) = doc.source() else {
            return;
        };
        let file = path.to_string_lossy().into_owned();
        let state = self.state.get(index);
        let Some(state) = state else {
            return;
        };
        // A file that has never been drawn has no model and no place worth writing down.
        let Some(editor) = state.edit.editor.as_ref() else {
            return;
        };
        let (row, column) = editor.line_col(editor.caret());
        let mut caret = Caret { row, column };
        // A file that was scrolled but never clicked keeps the row at the top of the view: the
        // caret never moved, so it says nothing about where the reader was reading.
        if caret.is_start() {
            let row = super::geometry::row_of_offset(state.view.edit_offset, state.view.row_height);
            caret = Caret { row: row.get(), column: 0 };
        }
        let folds = state.view.folds.pairs();
        self.places.record(&file, caret, folds);
    }
}

/// The fold column of a place line: `3-9,17-19`, or nothing when no block was folded.
fn parse_folds(text: &str) -> Vec<(usize, usize)> {
    text.split(',')
        .filter_map(|pair| {
            let (start, end) = pair.split_once('-')?;
            Some((start.parse().ok()?, end.parse().ok()?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Caret, MAX, Places};

    /// `record` without a fold, which most tests do not care about.
    fn record(places: &mut Places, file: &str, row: usize, column: usize) {
        places.record(file, Caret { row, column }, Vec::new());
    }

    #[test]
    fn a_place_survives_a_round_trip_through_the_text_block() {
        let mut places = Places::default();
        record(&mut places, r"D:\notes\a.txt", 12, 4);
        let again = Places::parse(&places.render());
        assert_eq!(again.get(r"D:\notes\a.txt"), Some(Caret { row: 12, column: 4 }));
    }

    #[test]
    fn a_reopened_file_keeps_its_own_place_and_not_another_files() {
        let mut places = Places::default();
        record(&mut places, "a.txt", 3, 0);
        record(&mut places, "b.txt", 9, 7);
        assert_eq!(places.get("a.txt"), Some(Caret { row: 3, column: 0 }));
        assert_eq!(places.get("b.txt"), Some(Caret { row: 9, column: 7 }));
        assert_eq!(places.get("c.txt"), None);
    }

    #[test]
    fn recording_a_file_again_replaces_its_place_instead_of_adding_a_second_one() {
        let mut places = Places::default();
        record(&mut places, "a.txt", 1, 0);
        record(&mut places, "a.txt", 40, 2);
        assert_eq!(places.get("a.txt"), Some(Caret { row: 40, column: 2 }));
        assert_eq!(places.render().lines().count(), 1);
    }

    #[test]
    fn the_oldest_file_is_forgotten_first_once_the_list_is_full() {
        let mut places = Places::default();
        for index in 0..MAX + 5 {
            record(&mut places, &format!("{index}.txt"), index, 0);
        }
        assert_eq!(places.render().lines().count(), MAX);
        assert_eq!(places.get("4.txt"), None, "the five oldest were dropped");
        assert_eq!(places.get("5.txt"), Some(Caret { row: 5, column: 0 }));
    }

    #[test]
    fn the_blocks_that_were_folded_come_back_with_the_place() {
        let mut places = Places::default();
        places.record("a.rs", Caret { row: 40, column: 2 }, vec![(3, 9), (17, 19)]);
        let again = Places::parse(&places.render());
        assert_eq!(again.folds("a.rs"), vec![(3, 9), (17, 19)]);
        assert_eq!(again.folds("b.rs"), Vec::new(), "no folds were ever recorded for b");
    }

    #[test]
    fn a_place_line_from_before_folds_existed_still_reads() {
        // The older shape has three columns; the fourth column is what marks a fold list.
        let places = Places::parse("7\t2\tC:\\notes\\a.txt\n");
        assert_eq!(places.get(r"C:\notes\a.txt"), Some(Caret { row: 7, column: 2 }));
        assert_eq!(places.folds(r"C:\notes\a.txt"), Vec::new());
    }

    #[test]
    fn a_fold_column_nothing_can_parse_costs_only_the_folds() {
        let places = Places::parse("7\t2\tnonsense\tok.txt\n");
        assert_eq!(places.get("ok.txt"), Some(Caret { row: 7, column: 2 }));
        assert_eq!(places.folds("ok.txt"), Vec::new());
    }

    #[test]
    fn a_place_line_that_cannot_be_read_is_skipped_and_not_a_panic() {
        let places = Places::parse("garbage\n\t\t\n7\t2\t\tok.txt\n");
        assert_eq!(places.get("ok.txt"), Some(Caret { row: 7, column: 2 }));
        assert_eq!(places.render().lines().count(), 1);
    }

    #[test]
    fn a_caret_at_the_top_is_recognised_as_no_place_at_all() {
        assert!(Caret { row: 0, column: 0 }.is_start());
        assert!(!Caret { row: 0, column: 3 }.is_start());
    }

    /// One file spelled two ways is one entry, and asks its place either way (#C21).
    #[test]
    fn one_file_spelled_two_ways_is_one_entry() {
        let mut places = Places::default();
        record(&mut places, "D:/CS/x.txt", 5, 2);
        record(&mut places, "D:\\CS\\x.txt", 9, 1);
        assert_eq!(places.render().lines().count(), 1, "{}", places.render());
        assert_eq!(places.get("D:/CS/x.txt"), Some(Caret { row: 9, column: 1 }));
        assert_eq!(places.get("D:\\CS\\x.txt"), Some(Caret { row: 9, column: 1 }));
    }

    /// A place at the very start, with nothing folded, is not a place: it is a file name (#C21).
    #[test]
    fn a_place_at_the_start_is_not_written_down() {
        let mut places = Places::default();
        record(&mut places, "a.txt", 0, 0);
        record(&mut places, "b.txt", 4, 0);
        let text = places.render();
        assert!(!text.contains("a.txt"), "the empty place is left out: {text}");
        assert!(text.contains("b.txt"), "{text}");
    }
}
