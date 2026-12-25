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

/// Turning a pixel offset into a row is the one sum that used to be spelled in several places.
///
/// `geometry.rs` owns it now. A second spelling — `edit_offset / row_height`, or scaling a row by
/// `row_h` with `f64` — is exactly how a click landed whole rows away from the glyph it pointed
/// at, and how "restore where I was reading" came back one screen off. Sizes such as
/// `row_h * 0.5` are fine: they do not name a row.
#[test]
fn only_the_geometry_module_turns_pixels_into_rows() {
    let mut files = Vec::new();
    sources(Path::new("src"), &mut files);
    assert!(files.len() > 100, "the walk found only {} files", files.len());

    // Reading an offset backwards, and scaling a *row index* by a row height. Keep this about
    // placing rows: `lines as f64 * row_h` is the height of the whole document, which is a size.
    let forbidden = ["edit_offset / ", "/ frame.row_h", "/ state.view.row_height"];

    let mut found = Vec::new();
    for file in &files {
        // The geometry owns the sum, and this file holds the list of spellings to look for. The
        // whole module is exempt by directory, not by file name: the files inside it get renamed
        // as it is tidied, and a name-based exemption silently stopped covering them.
        if file.ends_with(Path::new("limits_tests.rs"))
            || file.components().any(|part| part.as_os_str() == "geometry")
        {
            continue;
        }
        let text = std::fs::read_to_string(file).expect("a source file is readable text");
        for (number, line) in text.lines().enumerate() {
            // Comments may quote the old spelling to explain it.
            if line.trim_start().starts_with("//") {
                continue;
            }
            for needle in forbidden {
                if line.contains(needle) {
                    found.push(format!("{}:{}: {line}", file.display(), number + 1));
                }
            }
            if line.contains("as f64 * row_h") && !line.contains("content_height") {
                found.push(format!("{}:{}: {line}", file.display(), number + 1));
            }
        }
    }
    assert!(
        found.is_empty(),
        "pixels are turned into rows outside geometry.rs, which is how a click landed on the \
         wrong row:\n{}",
        found.join("\n")
    );
}
