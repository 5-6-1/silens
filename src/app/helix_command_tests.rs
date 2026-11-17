//! The `:` line's table: what a typed line means, and which lines the prompt offers.

use crate::app::helix_command::{Command, matches, parse};

/// The table's spellings for the commands this port can run, in the order hx lists them.
#[test]
fn every_row_of_the_table_parses_to_its_own_command() {
    let cases = [
        ("write", Command::Write),
        ("w", Command::Write),
        ("write-quit", Command::WriteQuit),
        ("wq", Command::WriteQuit),
        ("quit", Command::Quit),
        ("q", Command::Quit),
        ("quit!", Command::ForceQuit),
        ("quit-all", Command::QuitAll),
        ("qa", Command::QuitAll),
        ("write-all", Command::WriteAll),
        ("new", Command::New),
        ("buffer-next", Command::BufferNext),
        ("bn", Command::BufferNext),
        ("buffer-previous", Command::BufferPrevious),
        ("bp", Command::BufferPrevious),
        ("buffer-close", Command::BufferClose),
        ("bc", Command::BufferClose),
        ("open", Command::Open),
        ("o", Command::Open),
    ];
    for (line, expected) in cases {
        assert_eq!(parse(line), Some(expected), "{line}");
    }
}

/// `:open` is the one command that takes an argument; everything else ignores what follows it, the
/// way hx parses a line at its first blank.
#[test]
fn open_takes_the_path_the_line_names() {
    assert_eq!(parse("open notes.txt"), Some(Command::OpenPath("notes.txt".to_owned())));
    assert_eq!(parse("e /tmp/a b.txt"), Some(Command::OpenPath("/tmp/a b.txt".to_owned())));
    assert_eq!(parse("o"), Some(Command::Open));
    // The command word is what matters, not the alias's length.
    assert_eq!(parse("w notes.txt"), Some(Command::Write));
}

/// A line that names no command is answered on the prompt row, not run.
#[test]
fn an_unknown_command_is_not_run() {
    assert_eq!(parse(""), None);
    assert_eq!(parse("frobnicate"), None);
    assert_eq!(parse("qq"), None);
}

/// The empty line lists the whole table, and a prefix narrows it — that is what the card shows
/// while the reader is still typing.
#[test]
fn the_card_narrows_as_the_line_grows() {
    let all = matches("");
    assert!(all.len() >= 7, "the whole table is offered first: {all:?}");
    let w = matches("w");
    assert!(w.iter().any(|(name, _)| *name == "write"));
    assert!(w.iter().any(|(name, _)| *name == "write-quit"));
    assert!(w.iter().all(|(name, _)| name.starts_with('w')));
    assert!(matches("quit-all").iter().any(|(name, _)| *name == "quit-all"));
    assert!(matches("zz").is_empty());
}
