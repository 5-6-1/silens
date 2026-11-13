//! Grammars the reader drops in a folder.
//!
//! The set that ships inside `two-face` covers a lot, but not everything somebody writes in. A
//! `.sublime-syntax` file is a grammar in text form, and syntect can parse it, so a reader who
//! wants their language coloured puts the file next to their settings and it is there on the next
//! start — no build, no crate, no code.
//!
//! Two places are read, and the reader's own wins: `%APPDATA%\just-open\syntaxes` and `syntaxes`
//! beside the executable (a pack that came with this copy). A grammar that fails to parse is
//! skipped with one line on stderr: a broken pack must not cost the reader their editor.

use std::path::PathBuf;
use std::sync::OnceLock;

use syntect::parsing::{SyntaxDefinition, SyntaxSet};

const SUFFIX: &str = "sublime-syntax";

/// The grammar set in force: everything that ships, plus every pack that parses.
pub(crate) fn set() -> &'static SyntaxSet {
    static SET: OnceLock<SyntaxSet> = OnceLock::new();
    SET.get_or_init(build)
}

/// Folders a pack may live in, with whether it came with this copy.
pub(crate) fn dirs() -> Vec<(PathBuf, bool)> {
    let mut found = Vec::new();
    if let Some(settings) = crate::settings::path() {
        found.push((settings.with_file_name("syntaxes"), false));
    }
    if let Some(exe) =
        std::env::current_exe().ok().and_then(|exe| exe.parent().map(|dir| dir.to_path_buf()))
    {
        found.push((exe.join("syntaxes"), true));
    }
    found
}

/// Every file that will be read, in the order it is read, with whether it ships with this copy.
pub(crate) fn files() -> Vec<(PathBuf, bool)> {
    let mut found = Vec::new();
    for (dir, shipped) in dirs() {
        let mut here = sources(&dir);
        here.sort();
        found.extend(here.into_iter().map(|path| (path, shipped)));
    }
    found
}

fn sources(dir: &std::path::Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case(SUFFIX))
        })
        .collect()
}

fn build() -> SyntaxSet {
    let mut builder = two_face::syntax::extra_newlines().into_builder();
    for (path, _) in files() {
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => {
                eprintln!("[syntax pack] {}: {error}", path.display());
                continue;
            }
        };
        // `true`: rows keep their line breaks, the way the set we start from does.
        match SyntaxDefinition::load_from_str(&text, true, None) {
            Ok(grammar) => builder.add(grammar),
            Err(error) => eprintln!("[syntax pack] {}: {error}", path.display()),
        }
    }
    builder.build()
}

/// What is on offer, one line per file: `名字  来源  路径`, or `—  损坏  path` when it did not parse.
pub(crate) fn report() -> String {
    let files = files();
    if files.is_empty() {
        return "no syntax packs\n".to_owned();
    }
    let mut out = String::new();
    for (path, shipped) in files {
        let name = name_of(&path).unwrap_or_else(|| "—".to_owned());
        let origin = if shipped { "shipped" } else { "own" };
        out.push_str(&format!("{name}\t{origin}\t{}\n", path.display()));
    }
    out
}

/// The extensions packs claim, read once. A mutex rather than a `OnceLock` so a test that writes
/// a pack can drop it.
static EXTENSIONS: std::sync::Mutex<Option<Vec<String>>> = std::sync::Mutex::new(None);

/// Does a pack claim this extension? Answered from the pack files alone, so asking about a
/// `.txt` does not pay for building the whole grammar set.
pub(crate) fn covers(suffix: &str) -> bool {
    let mut slot = EXTENSIONS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let extensions = slot.get_or_insert_with(read_extensions);
    extensions.iter().any(|known| known.eq_ignore_ascii_case(suffix))
}

#[cfg(test)]
pub(crate) fn forget_extensions() {
    let mut slot = EXTENSIONS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    *slot = None;
}

fn read_extensions() -> Vec<String> {
    let mut found = Vec::new();
    for (path, _) in files() {
        let Some(text) = std::fs::read_to_string(&path).ok() else {
            continue;
        };
        let Ok(grammar) = SyntaxDefinition::load_from_str(&text, true, None) else {
            continue;
        };
        found.extend(grammar.file_extensions);
    }
    found
}

/// The grammar whose own `first_line_match` claims this line, if any.
///
/// This is how a file with no extension (a script with `#!/usr/bin/env lua`) still gets colour:
/// the grammar set is the only thing that can read a shebang the way its author meant it.
pub(crate) fn first_line_hint(line: &str) -> Option<String> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    if let Some(hint) = shebang_hint(line) {
        return Some(hint.to_owned());
    }
    set().find_syntax_by_first_line(line).map(|syntax| syntax.name.clone())
}

/// The suffix whose grammar a `#!` line names, if it names one we know.
///
/// Read here rather than left to the grammar's `first_line_match`: not every syntax in the set
/// carries one, and a script that starts with `#!/usr/bin/env lua` has said what it is.
fn shebang_hint(line: &str) -> Option<&'static str> {
    let rest = line.strip_prefix("#!")?;
    let mut words = rest.split_whitespace();
    let mut command = words.next().unwrap_or_default();
    // `#!/usr/bin/env lua` names the interpreter in the second word.
    if command.rsplit('/').next() == Some("env") {
        command = words.next().unwrap_or_default();
    }
    let name = command.rsplit('/').next().unwrap_or_default();
    // `python3` and `node18` are still python and node.
    let base: String = name.chars().take_while(|letter| letter.is_ascii_alphabetic()).collect();
    Some(match base.as_str() {
        "python" => "py",
        "ruby" => "rb",
        "perl" => "pl",
        "node" | "nodejs" => "js",
        "lua" => "lua",
        "sh" | "bash" | "zsh" | "dash" | "ksh" => "sh",
        "php" => "php",
        "pwsh" | "powershell" => "ps1",
        "tclsh" | "wish" => "tcl",
        "awk" | "gawk" => "awk",
        _ => return None,
    })
}

fn name_of(path: &std::path::Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    SyntaxDefinition::load_from_str(&text, true, None).ok().map(|grammar| grammar.name)
}

#[cfg(test)]
#[path = "syntax_packs_tests.rs"]
mod syntax_packs_tests;
