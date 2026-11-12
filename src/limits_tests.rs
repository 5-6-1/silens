//! Guards that keep the codebase the size it claims to be.
//!
//! The line budget is a design rule, not a taste: a file that fits on one screen is a file that
//! can be read in one sitting, and reaching the budget is the signal to split along a seam
//! instead of discovering the seam later. Written down as a test so it fails at the moment a
//! change crosses the line, not at review time.

use std::path::{Path, PathBuf};

/// The most lines any `.rs` this project writes may have.
const BUDGET: usize = 350;

/// Every `.rs` under `dir`, recursively.
fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn every_source_file_stays_inside_the_line_budget() {
    let mut files = Vec::new();
    sources(Path::new("src"), &mut files);
    // `cargo test` runs with the crate root as its directory; a walk that found almost nothing
    // means it ran somewhere else, and then the budget would be checked against no files.
    assert!(files.len() > 100, "the walk found only {} files", files.len());

    let mut over = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(file).expect("a source file is readable text");
        let lines = text.lines().count();
        if lines > BUDGET {
            over.push(format!("{}: {lines} lines", file.display()));
        }
    }
    assert!(
        over.is_empty(),
        "these files are over the {BUDGET} line budget, split them along a seam:\n{}",
        over.join("\n")
    );
}
