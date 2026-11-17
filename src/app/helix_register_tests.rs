//! What the registers keep, and what `"` does with the name typed after it.

use super::{Registers, keys};

#[test]
fn a_plain_register_gives_back_what_it_was_given() {
    let mut registers = Registers::default();
    registers.write('a', "one ".to_owned());
    assert_eq!(registers.read('a').as_deref(), Some("one "));
    // A second write replaces the first, the way hx's `Registers::write` does.
    registers.write('a', "two ".to_owned());
    assert_eq!(registers.read('a').as_deref(), Some("two "));
}

#[test]
fn the_black_hole_keeps_nothing() {
    let mut registers = Registers::default();
    registers.write('_', "one ".to_owned());
    assert_eq!(registers.read('_'), None);
    assert!(registers.rows().is_empty());
}

#[test]
fn the_card_lists_the_first_line_of_each_register() {
    let mut registers = Registers::default();
    registers.write('a', "one two\nthree".to_owned());
    registers.write('b', "four".to_owned());
    assert_eq!(registers.rows(), vec![('a', "one two".to_owned()), ('b', "four".to_owned())]);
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
