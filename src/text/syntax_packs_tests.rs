//! A grammar in a file is a grammar the set has.

use super::*;

fn pack(name: &str, extensions: &str, scope: &str) -> String {
    format!(
        "%YAML 1.2\n---\nname: {name}\nfile_extensions:\n  - {extensions}\nscope: {scope}\ncontexts:\n  main:\n    - match: '\\b(fn|let)\\b'\n      scope: keyword.control\n"
    )
}

#[test]
fn a_pack_file_adds_a_grammar_the_set_lacks() {
    let (dir, _) = dirs().into_iter().next().expect("a folder for the reader's own packs");
    std::fs::create_dir_all(&dir).expect("the folder");
    let path = dir.join("tiny-test.sublime-syntax");
    std::fs::write(&path, pack("TinyTest", "tinytest", "source.tinytest")).expect("a pack");

    // Built here rather than through `set()`: the cache would keep a set from before the file.
    let set = build();
    let grammar = set.find_syntax_by_extension("tinytest").expect("the pack is in the set");
    assert_eq!(grammar.name, "TinyTest");
    assert!(
        set.find_syntax_by_extension("rs").is_some(),
        "and the grammars that ship are still there"
    );

    std::fs::remove_file(&path).ok();
}

#[test]
fn a_pack_that_does_not_parse_costs_only_itself() {
    let (dir, _) = dirs().into_iter().next().expect("a folder for the reader's own packs");
    std::fs::create_dir_all(&dir).expect("the folder");
    let path = dir.join("broken-test.sublime-syntax");
    std::fs::write(&path, "this is not yaml: [").expect("a broken pack");

    let set = build();
    assert!(set.find_syntax_by_extension("rs").is_some(), "the rest of the set survives");

    std::fs::remove_file(&path).ok();
}

#[test]
fn a_folder_lists_the_files_it_would_read() {
    let (dir, _) = dirs().into_iter().next().expect("a folder for the reader's own packs");
    std::fs::create_dir_all(&dir).expect("the folder");
    std::fs::write(dir.join("listed.sublime-syntax"), pack("Listed", "listed", "source.listed"))
        .expect("a pack");
    std::fs::write(dir.join("ignored.txt"), "not a grammar").expect("a stray file");

    let names: Vec<String> = files()
        .into_iter()
        .map(|(path, _)| path.file_name().unwrap_or_default().to_string_lossy().into_owned())
        .collect();
    assert!(
        names.contains(&"listed.sublime-syntax".to_owned()),
        "the pack is picked up: {names:?}"
    );
    assert!(!names.contains(&"ignored.txt".to_owned()), "anything else is left alone");

    std::fs::remove_file(dir.join("listed.sublime-syntax")).ok();
    std::fs::remove_file(dir.join("ignored.txt")).ok();
}

#[test]
fn a_pack_extension_is_known_without_building_the_whole_set() {
    let (dir, _) = dirs().into_iter().next().expect("a folder for the reader's own packs");
    std::fs::create_dir_all(&dir).expect("the folder");
    std::fs::write(
        dir.join("covers-test.sublime-syntax"),
        pack("CoversTest", "coverstest", "source.covers"),
    )
    .expect("a pack");
    forget_extensions();

    assert!(covers("coverstest"), "the pack's extension is answered from the pack file");
    assert!(covers("CoversTest"), "case does not matter");
    assert!(!covers("nobody-claims-this"), "and an unknown one stays unknown");

    std::fs::remove_file(dir.join("covers-test.sublime-syntax")).ok();
    forget_extensions();
}

#[test]
fn a_shebang_says_which_language_a_file_without_a_name_is() {
    assert_eq!(first_line_hint("#!/usr/bin/env lua").as_deref(), Some("lua"));
    assert_eq!(first_line_hint("#!/bin/bash -e").as_deref(), Some("sh"));
    assert_eq!(first_line_hint("#!/usr/bin/python3").as_deref(), Some("py"));
    // `env -S` leaves the interpreter to the grammar set's own `first_line_match`.
    assert!(first_line_hint("#!/usr/bin/env -S node --experimental").is_some());
    assert_eq!(first_line_hint("just text, no shebang"), None);
}
