//! What the registers keep, what the computed ones report, and what `"` does with the name typed
//! after it.

use super::{Registers, keys};
use crate::app::doc::Doc;
use crate::app::helix::{Helix, Range};

/// A document and a selection set for the computed registers to read.
fn view(text: &str) -> (Doc, Helix) {
    let mut helix = Helix::default();
    helix.range = Range::new(0, 3);
    (Doc::new(text.to_owned()), helix)
}

#[test]
fn a_plain_register_gives_back_what_it_was_given() {
    let (doc, helix) = view("one two");
    let mut registers = Registers::default();
    registers.write('a', "one ".to_owned()).expect("a plain register takes a write");
    assert_eq!(registers.read('a', &doc, &helix).as_deref(), Some("one "));
    // A second write replaces the first, the way hx's `Registers::write` does.
    registers.write('a', "two ".to_owned()).expect("a plain register takes a write");
    assert_eq!(registers.read('a', &doc, &helix).as_deref(), Some("two "));
}

#[test]
fn the_black_hole_keeps_nothing() {
    let (doc, helix) = view("one two");
    let mut registers = Registers::default();
    registers.write('_', "one ".to_owned()).expect("the black hole accepts and drops");
    assert_eq!(registers.read('_', &doc, &helix), None);
    assert!(registers.rows().is_empty());
}

#[test]
fn the_card_lists_the_first_line_of_each_register() {
    let (doc, helix) = view("one two");
    let mut registers = Registers::default();
    registers.write('a', "one two\nthree".to_owned()).expect("a plain register");
    registers.write('b', "four".to_owned()).expect("a plain register");
    assert_eq!(registers.rows(), vec![('a', "one two".to_owned()), ('b', "four".to_owned())]);
    // And the six hx names read back as hx computes them.
    assert_eq!(registers.read('#', &doc, &helix).as_deref(), Some("1"));
    assert_eq!(registers.read('.', &doc, &helix).as_deref(), Some("one"));
    assert_eq!(registers.read('%', &doc, &helix).as_deref(), Some("[scratch]"));
}

#[test]
fn a_computed_register_refuses_a_write_with_hx_wording() {
    let mut registers = Registers::default();
    for name in ['#', '.', '%'] {
        let error =
            registers.write(name, "x".to_owned()).expect_err("computed registers are read-only");
        assert_eq!(error, format!("Register {name} does not support writing"));
    }
}

#[test]
fn the_count_register_names_every_selection() {
    let (doc, mut helix) = view("one two\n");
    helix.others = vec![Range::new(4, 7)];
    let registers = Registers::default();
    assert_eq!(registers.read('#', &doc, &helix).as_deref(), Some("1\n2"));
    assert_eq!(registers.read('.', &doc, &helix).as_deref(), Some("one\ntwo"));
}

#[test]
fn the_path_register_names_the_file_it_was_told_about() {
    let (doc, helix) = view("one two");
    let mut registers = Registers::default();
    registers.set_path(Some("C:/tmp/notes.txt".to_owned()));
    assert_eq!(registers.read('%', &doc, &helix).as_deref(), Some("C:/tmp/notes.txt"));
}

#[test]
fn quote_takes_the_next_character_as_its_name() {
    let mut registers = Registers::default();
    assert_eq!(keys(&mut registers, &['"'], false), Some(false));
    assert!(registers.waiting);
    assert_eq!(registers.selected, None);
    assert_eq!(keys(&mut registers, &['a'], false), Some(false));
    assert!(!registers.waiting);
    assert_eq!(registers.selected, Some('a'));
    // The name is not a command for the translator to see.
    assert_eq!(keys(&mut registers, &['w'], false), None);
}

#[test]
fn a_second_quote_names_the_unnamed_register() {
    let mut registers = Registers { selected: Some('a'), ..Registers::default() };
    assert_eq!(keys(&mut registers, &['"'], false), Some(false));
    assert_eq!(keys(&mut registers, &['"'], false), Some(false));
    assert_eq!(registers.selected, None);
}

#[test]
fn escape_drops_the_wait_and_keeps_the_old_name() {
    let mut registers = Registers { selected: Some('a'), ..Registers::default() };
    assert_eq!(keys(&mut registers, &['"'], false), Some(false));
    assert_eq!(keys(&mut registers, &[], true), Some(false));
    assert!(!registers.waiting);
    assert_eq!(registers.selected, Some('a'));
}
