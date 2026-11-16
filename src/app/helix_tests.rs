//! What each Helix key means, tested through the translator alone.
//!
//! The editor is not involved except where a test says so: `feed` is a pure function of state and
//! key, so a rule can be pinned without a window, and the few document tests prove the step that
//! comes out actually edits the bytes.

use super::super::doc::Doc;
use super::super::helix_apply::apply;
use super::{Helix, Insert, Key, Mode, Motion, Step};

fn typed(keys: &str) -> Vec<Option<Step>> {
    let mut helix = Helix::default();
    keys.chars().map(|ch| helix.feed(Key::Char(ch))).collect()
}

/// Every step a key sequence produces, in order.
fn steps(keys: &str) -> Vec<Step> {
    typed(keys).into_iter().flatten().collect()
}

fn one(keys: &str) -> Step {
    let mut found = steps(keys);
    assert_eq!(found.len(), 1, "{keys:?} should mean exactly one step, got {found:?}");
    found.remove(0)
}

/// The last step of a sequence: `vd` first starts a selection, then deletes it.
fn last(keys: &str) -> Step {
    steps(keys).pop().expect("the sequence should produce a step")
}

fn edit(text: &str, caret: usize, keys: &str) -> String {
    let mut helix = Helix::default();
    let mut doc = Doc::new(text.to_owned());
    doc.move_caret(caret, false);
    for ch in keys.chars() {
        if let Some(step) = helix.feed(Key::Char(ch)) {
            let yank = helix.yank().to_owned();
            let done = apply(&mut doc, step, Some(&yank));
            if let Some(text) = done.yanked {
                helix.set_yank(text);
            }
        }
    }
    doc.slice(0, doc.len())
}

#[test]
fn a_letter_moves_instead_of_typing() {
    assert_eq!(one("l"), Step::Move { motion: Motion::Right, count: 1, extend: false });
    assert_eq!(one("h"), Step::Move { motion: Motion::Left, count: 1, extend: false });
    assert_eq!(one("w"), Step::Move { motion: Motion::WordForward, count: 1, extend: false });
}

#[test]
fn a_count_multiplies_the_motion() {
    assert_eq!(one("3l"), Step::Move { motion: Motion::Right, count: 3, extend: false });
    assert_eq!(one("12w"), Step::Move { motion: Motion::WordForward, count: 12, extend: false });
}

#[test]
fn zero_is_the_start_of_the_line_but_digits_make_a_count() {
    assert_eq!(one("0"), Step::Move { motion: Motion::LineStart, count: 1, extend: false });
    assert_eq!(one("10l"), Step::Move { motion: Motion::Right, count: 10, extend: false });
}

#[test]
fn file_motions_are_gg_and_capital_g() {
    assert_eq!(one("gg"), Step::Move { motion: Motion::FileStart, count: 1, extend: false });
    assert_eq!(one("G"), Step::Move { motion: Motion::FileEnd, count: 1, extend: false });
    assert_eq!(one("12G"), Step::Move { motion: Motion::GotoLine(12), count: 1, extend: false });
}

#[test]
fn find_takes_its_character_from_the_next_key() {
    assert_eq!(
        one("fa"),
        Step::Move {
            motion: Motion::Find { target: 'a', forward: true, till: false },
            count: 1,
            extend: false,
        }
    );
    assert_eq!(
        one("Tb"),
        Step::Move {
            motion: Motion::Find { target: 'b', forward: false, till: true },
            count: 1,
            extend: false,
        }
    );
}

#[test]
fn the_operators_ask_for_a_motion_then_act() {
    assert_eq!(one("dw"), Step::Delete { motion: Some(Motion::WordForward), count: 1 });
    assert_eq!(one("c2w"), Step::Change { motion: Some(Motion::WordForward), count: 2 });
    // The same key twice means the whole line.
    assert_eq!(one("dd"), Step::Delete { motion: Some(Motion::Line), count: 1 });
    assert_eq!(one("yy"), Step::Yank { motion: Some(Motion::Line), count: 1 });
}

#[test]
fn a_count_before_an_operator_reaches_its_motion() {
    assert_eq!(
        one("d3w"),
        Step::Delete { motion: Some(Motion::WordForward), count: 3 },
        "3 belongs to the motion, as in Helix"
    );
}

#[test]
fn selection_first_makes_d_act_on_the_selection() {
    assert_eq!(last("vd"), Step::Delete { motion: None, count: 1 });
    assert_eq!(last("vc"), Step::Change { motion: None, count: 1 });
    assert_eq!(last("vy"), Step::Yank { motion: None, count: 1 });
}

#[test]
fn v_starts_a_selection_without_moving() {
    assert_eq!(one("v"), Step::Move { motion: Motion::Right, count: 0, extend: true });
    assert_eq!(last("vl"), Step::Move { motion: Motion::Right, count: 1, extend: true });
}

#[test]
fn the_insert_entries_switch_mode_and_apply_switches_back() {
    let mut helix = Helix::default();
    assert_eq!(helix.feed(Key::Char('i')), Some(Step::Insert(Insert::Before)));
    assert_eq!(helix.mode(), Mode::Insert);
    assert_eq!(helix.feed(Key::Char('a')), None, "typing belongs to the editor now");
    assert_eq!(helix.feed(Key::Escape), Some(Step::Escape));
    assert_eq!(helix.mode(), Mode::Normal);
}

#[test]
fn escape_leaves_normal_mode_quietly() {
    let mut helix = Helix::default();
    let _ = helix.feed(Key::Char('d'));
    assert_eq!(helix.feed(Key::Escape), None, "nothing was selected");
    // The pending operator is gone, so the next key is a fresh command.
    assert_eq!(one_after_escape(), Step::Move { motion: Motion::Right, count: 1, extend: false });
}

fn one_after_escape() -> Step {
    let mut helix = Helix::default();
    let _ = helix.feed(Key::Char('d'));
    let _ = helix.feed(Key::Escape);
    helix.feed(Key::Char('l')).expect("l is a motion")
}

#[test]
fn an_unknown_key_drops_what_was_pending() {
    let mut helix = Helix::default();
    assert_eq!(helix.feed(Key::Char('z')), None);
    assert_eq!(
        helix.feed(Key::Char('l')),
        Some(Step::Move { motion: Motion::Right, count: 1, extend: false })
    );
}

#[test]
fn dw_deletes_one_word() {
    assert_eq!(edit("one two three", 0, "dw"), "two three");
}

#[test]
fn dd_clears_a_line() {
    assert_eq!(edit("first\nsecond\n", 0, "dd"), "second\n");
}

#[test]
fn x_deletes_a_character_and_a_count_deletes_several() {
    assert_eq!(edit("abcdef", 0, "x"), "bcdef");
    assert_eq!(edit("abcdef", 0, "3x"), "def");
}

#[test]
fn y_then_p_round_trips_through_the_register() {
    assert_eq!(edit("ab", 0, "ylp"), "aab", "yank a character, paste it after the caret");
}

#[test]
fn o_opens_a_line_below_and_keeps_the_caret_there() {
    let mut helix = Helix::default();
    let mut doc = Doc::new("ab\ncd\n".to_owned());
    doc.move_caret(doc.index_of(0, 0), false);
    let step = helix.feed(Key::Char('o')).expect("o opens a line");
    let done = apply(&mut doc, step, None);
    assert!(done.changed);
    assert_eq!(doc.slice(0, doc.len()), "ab\n\ncd\n");
    let (line, _) = doc.line_col(doc.caret());
    assert_eq!(line, 1, "the new line is where typing continues");
}

#[test]
fn capital_a_goes_to_the_end_of_the_line() {
    let mut helix = Helix::default();
    let mut doc = Doc::new("abc\ndef".to_owned());
    let step = helix.feed(Key::Char('A')).expect("A enters insert at the end");
    apply(&mut doc, step, None);
    assert_eq!(doc.caret(), 3);
}

#[test]
fn f_finds_within_the_line() {
    let mut helix = Helix::default();
    let mut doc = Doc::new("abcabc\n".to_owned());
    assert_eq!(helix.feed(Key::Char('f')), None, "f waits for its character");
    let step = helix.feed(Key::Char('b')).expect("the character finishes the find");
    apply(&mut doc, step, None);
    assert_eq!(doc.caret(), 1);
}
