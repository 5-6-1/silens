//! A startup probe for the search path: `JUST_OPEN_FIND=<needle>` opens the file given on the
//! command line, searches the whole document, reports what it found, and exits.
//!
//! It exists because the search cannot be verified by pressing keys in an automated session:
//! the same code path (`Doc::find`) is exercised, but deterministically.

use std::path::PathBuf;

use super::doc::Doc;

/// Runs the probe when the environment asks for it. Returns whether it ran.
pub(crate) fn run_if_requested() -> bool {
    if let Some(spec) = std::env::var_os("JUST_OPEN_FOLDER") {
        folder(&spec.to_string_lossy());
        return true;
    }
    if std::env::var_os("JUST_OPEN_EDITOR").is_some() {
        report_editor();
        return true;
    }
    if std::env::var_os("JUST_OPEN_MODEL").is_some() {
        report_model();
        return true;
    }
    if let Some(needle) = std::env::var_os("JUST_OPEN_FIND_MAPPED") {
        report_mapped_find(&needle.to_string_lossy());
        return true;
    }
    if let Some(line) = std::env::var_os("JUST_OPEN_GOTO") {
        report_goto(line.to_string_lossy().parse().unwrap_or(1));
        return true;
    }
    let Some(needle) = std::env::var_os("JUST_OPEN_FIND") else {
        return false;
    };
    let Some(path) = std::env::args().nth(1).map(PathBuf::from) else {
        println!("[find] no file given");
        return true;
    };
    let needle = needle.to_string_lossy().into_owned();
    run(&path, &needle);
    true
}

fn run(path: &std::path::Path, needle: &str) {
    let started = std::time::Instant::now();
    let doc = match Doc::load(path) {
        Ok(doc) => doc,
        Err(error) => {
            println!("[find] cannot open {}: {error}", path.display());
            return;
        }
    };
    let loaded = started.elapsed();
    let started = std::time::Instant::now();
    let hits = doc.find(needle, false);
    let searched = started.elapsed();
    println!(
        "[find] {} hits for {:?} in {} lines (load {:.1} ms, search {:.1} ms)",
        hits.len(),
        needle,
        doc.line_count(),
        loaded.as_secs_f64() * 1000.0,
        searched.as_secs_f64() * 1000.0,
    );
    for (start, _) in hits.iter().take(3) {
        let index = doc.char_of_byte(*start);
        let (line, _) = doc.line_col(index);
        println!("[find]   hit at byte {start} -> line {}", line + 1);
    }
}

/// Report how the model sees the file given on the command line.
///
/// The 544-line cap shipped because the backend was chosen from the *loaded window's*
/// size. This probe states the decision and the evidence, so that class of mistake is
/// visible without a window: it prints the file's size, the model's backend and its
/// line count, and fails when a large file got a window-sized model.
fn report_model() {
    let Some(path) = std::env::args().nth(1).map(PathBuf::from) else {
        println!("[model] no file given");
        return;
    };
    let started = std::time::Instant::now();
    let doc = match Doc::load(&path) {
        Ok(doc) => doc,
        Err(error) => {
            println!("[model] cannot open {}: {error}", path.display());
            return;
        }
    };
    let loaded = started.elapsed();
    let file_size = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
    let lines = doc.line_count();
    // One backend now: Zed's rope, whatever the size.
    let backend = "rope";
    println!(
        "[model] file={} bytes backend={backend} lines={lines} load={:.1} ms",
        file_size,
        loaded.as_secs_f64() * 1000.0
    );
    // A file above the threshold must not be held as one flat string of window size.
    let covered = file_size <= 256 * 1024 || lines > 1000;
    if !covered {
        println!("[model] FAIL: a large file got {lines} lines");
        std::process::exit(1);
    }
}

/// Exercise the new editor model from the command line: open, edit, undo, time it.
///
/// The viewer is still on the old model; this probe proves the new one works on the real
/// files, including an 80 MB one, before the painter is rewired.
fn report_editor() {
    let Some(path) = std::env::args().nth(1).map(PathBuf::from) else {
        println!("[editor] no file given");
        return;
    };
    let started = std::time::Instant::now();
    let mut editor = match super::editor_model::Editor::open(&path) {
        Ok(editor) => editor,
        Err(error) => {
            println!("[editor] cannot open {}: {error}", path.display());
            return;
        }
    };
    let opened = started.elapsed().as_secs_f64() * 1000.0;
    println!(
        "[editor] {} rows, {} bytes, open {:.1} ms",
        editor.line_count(),
        editor.len(),
        opened
    );
    editor.move_caret(0, false);
    let started = std::time::Instant::now();
    editor.insert("X");
    let inserted = started.elapsed().as_secs_f64() * 1000.0;
    let started = std::time::Instant::now();
    let undone = editor.undo();
    let undone_ms = started.elapsed().as_secs_f64() * 1000.0;
    println!(
        "[editor] insert {inserted:.2} ms, undo {undone_ms:.2} ms (undone={undone}), {} bytes",
        editor.len()
    );
    let head: String = editor.line_prefix(0, 24);
    println!("[editor] row 0: {head:?}");
    let (row, column) = editor.line_col(editor.caret());
    println!("[editor] caret at {row}:{column}");
}

/// What the jump dialog asks the model: the byte of a 1-based line, then its row back.
fn report_goto(line: usize) {
    let Some(path) = std::env::args().nth(1).map(PathBuf::from) else {
        println!("[goto] no file given");
        return;
    };
    let started = std::time::Instant::now();
    let mapped = match crate::app::mapped::Mapped::open(&path) {
        Ok(mapped) => mapped,
        Err(error) => {
            println!("[goto] cannot map {}: {error}", path.display());
            return;
        }
    };
    let mapped_ms = started.elapsed().as_secs_f64() * 1000.0;
    let waited = std::time::Instant::now();
    // The app shows progress instead of waiting; a probe can afford to poll.
    while mapped.progress().is_some() {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let index_ms = waited.elapsed().as_secs_f64() * 1000.0;
    let doc = crate::app::doc::Doc::from_mapped(std::sync::Arc::new(mapped));

    let jump = std::time::Instant::now();
    let row = line.saturating_sub(1).min(doc.line_count().saturating_sub(1));
    let byte = doc.index_of(row, 0);
    let jumped = jump.elapsed().as_secs_f64() * 1000.0;
    let (landed, column) = doc.line_col(byte);
    println!(
        "[goto] {} lines; asked {line} -> row {} col {column} at byte {byte} (map {mapped_ms:.3} ms, index {index_ms:.1} ms, jump {jumped:.3} ms)",
        doc.line_count(),
        landed + 1
    );
    assert_eq!(landed, row, "the jump landed on the requested row");
}

/// The same search the find bar runs, but against the mapping instead of the rope.
fn report_mapped_find(needle: &str) {
    let Some(path) = std::env::args().nth(1).map(PathBuf::from) else {
        println!("[find-mapped] no file given");
        return;
    };
    let mapped = match crate::app::mapped::Mapped::open(&path) {
        Ok(mapped) => mapped,
        Err(error) => {
            println!("[find-mapped] cannot map {}: {error}", path.display());
            return;
        }
    };
    while mapped.progress().is_some() {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let doc = crate::app::doc::Doc::from_mapped(std::sync::Arc::new(mapped));
    println!("[find-mapped] {} lines, {} bytes", doc.line_count(), doc.len());
    let started = std::time::Instant::now();
    let hits = doc.find_within(needle, false, usize::MAX);
    println!(
        "[find-mapped] {:?}: {} hits in {:.1} ms",
        needle,
        hits.len(),
        started.elapsed().as_secs_f64() * 1000.0
    );
    for (start, _) in hits.iter().take(3) {
        println!("[find-mapped]   row {}", doc.line_col(*start).0 + 1);
    }
}

/// `dir|query`: walk the folder the way the sidebar does, then print what it found.
fn folder(spec: &str) {
    let (dir, query) = spec.rsplit_once('|').unwrap_or((spec, ""));
    let started = std::time::Instant::now();
    let options = crate::app::matcher::Options { case: false, regex: false, whole: false };
    let mut walk = match crate::app::folder_search::Walk::start(dir.into(), query, options) {
        Ok(walk) => walk,
        Err(error) => {
            eprintln!(
                "{}",
                crate::i18n::tf(
                    "probe-compile",
                    &[("error", crate::i18n::Val::Str(error.to_string()))],
                )
            );
            return;
        }
    };
    let mut frames = 0;
    let mut worst = std::time::Duration::ZERO;
    loop {
        let slice = std::time::Instant::now();
        if walk.step(std::time::Duration::from_millis(6)) {
            break;
        }
        worst = worst.max(slice.elapsed());
        frames += 1;
    }
    println!(
        "folder {dir} for {query:?}: {} hits in {} files, {frames} slices, worst slice {:.1} ms, total {:.1} ms",
        walk.hits().len(),
        walk.files_scanned(),
        worst.as_secs_f64() * 1000.0,
        started.elapsed().as_secs_f64() * 1000.0
    );
    for hit in walk.hits().iter().take(10) {
        println!("  {}:{} {}", hit.path.display(), hit.line, hit.text);
    }
}
