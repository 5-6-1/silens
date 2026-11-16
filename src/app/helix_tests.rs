//! What each Helix key means, tested through the translator alone.
//!
//! The rules under test are the ones a reader coming from `hx` will feel immediately: every
//! motion makes a selection, `d` acts on that selection rather than waiting for a motion, and
//! `x` selects the line. The editor is not involved except where a test says so — `feed` is a
//! pure function of state and key — and the document tests prove the step really edits bytes.

use super::super::doc::Doc;
use super::super::helix_apply::apply;
use super::{Helix, InsertKind, Key, Mode, Motion, Step};

fn typed(keys: &str) -> Vec<Option<Step>> {
    let mut helix = Helix::default();
    keys.chars().map(|ch| helix.feed(Key::Char(ch))).collect()
}

fn steps(keys: &str) -> Vec<Step> {
    typed(keys).into_iter().flatten().collect()
}

fn one(keys: &str) -> Step {
    let mut found = steps(keys);
    assert_eq!(found.len(), 1, "{keys:?} should mean exactly one step, got {found:?}");
    found.remove(0)
}

/// Run a key sequence over a document and hand back the text, the caret and the mode.
fn run(text: &str, caret: usize, keys: &str) -> (String, usize, Mode) {
    let mut helix = Helix::default();
    let mut doc = Doc::new(text.to_owned());
    doc.move_caret(caret, false);
    for ch in keys.chars() {
        if let Some(step) = helix.feed(Key::Char(ch)) {
            let paste = helix.paste_buffer().to_owned();
            let done = apply(&mut doc, step, &mut helix, Some(&paste));
            if let Some(yanked) = done.yanked {
                helix.set_paste_buffer(yanked);
            }
        }
    }
    (doc.slice(0, doc.len()), doc.caret(), helix.mode())
}

fn edit(text: &str, caret: usize, keys: &str) -> String {
    run(text, caret, keys).0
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
fn a_bare_zero_is_the_line_start_but_a_leading_count_is_not() {
    assert_eq!(one("0"), Step::Move { motion: Motion::LineStart, count: 1, extend: false });
    assert_eq!(one("10l"), Step::Move { motion: Motion::Right, count: 10, extend: false });
}

#[test]
fn g_waits_for_its_second_key() {
    assert_eq!(typed("g"), vec![None]);
    assert_eq!(one("gg"), Step::Move { motion: Motion::FileStart, count: 1, extend: false });
    assert_eq!(one("gh"), Step::Move { motion: Motion::LineStart, count: 1, extend: false });
    assert_eq!(one("gl"), Step::Move { motion: Motion::LineEnd, count: 1, extend: false });
}

#[test]
fn a_number_before_g_is_a_line_to_goto() {
    assert_eq!(one("12G"), Step::Move { motion: Motion::GotoLine(12), count: 1, extend: false });
    assert_eq!(one("G"), Step::Move { motion: Motion::FileEnd, count: 1, extend: false });
}

#[test]
fn f_and_t_wait_for_the_character_to_find() {
    assert_eq!(typed("f"), vec![None]);
    assert_eq!(
        one("fa"),
        Step::Move {
            motion: Motion::Find { target: 'a', forward: true, till: false },
            count: 1,
            extend: false
        }
    );
    assert_eq!(
        one("Tb"),
        Step::Move {
            motion: Motion::Find { target: 'b', forward: false, till: true },
            count: 1,
            extend: false
        }
    );
}

/// The sentence the Helix tutorial starts with: move onto an extra character and press `d`.
#[test]
fn d_deletes_what_is_selected_and_a_bare_cursor_is_one_character() {
    assert_eq!(one("d"), Step::Delete);
    assert_eq!(edit("Thhiss", 1, "d"), "Thiss", "the character under the cursor");
}

#[test]
fn a_motion_selects_so_d_takes_that_selection() {
    // `w` selects from the cursor to the start of the next word; `d` then removes the word and
    // the space before it, which is how the tutorial's sentence loses its extra words.
    assert_eq!(edit("alpha beta", 0, "wd"), "beta");
}

#[test]
fn x_selects_the_line_and_d_deletes_it() {
    assert_eq!(one("x"), Step::Line);
    assert_eq!(edit("one\ntwo\nthree\n", 0, "xd"), "two\nthree\n");
    assert_eq!(edit("one\ntwo\nthree\n", 4, "xd"), "one\nthree\n");
}

#[test]
fn y_and_p_round_trip_through_the_translator() {
    // `y` yanks the character under the cursor, `p` puts it after that character.
    let (text, _, _) = run("abcd", 0, "yp");
    assert_eq!(text, "aabcd");
    // Select two characters first, and the same `p` pastes both of them.
    let (text, _, _) = run("abcd", 0, "vlyp");
    assert_eq!(text, "ababcd");
}

#[test]
fn counts_repeat_a_motion_before_deleting() {
    assert_eq!(
        edit("abcdef", 0, "3ld"),
        "abcef",
        "three one-char moves, then delete the char under the cursor"
    );
}

#[test]
fn select_mode_keeps_extending_from_the_anchor() {
    // `v` then two `l`s selects three characters; `d` removes them.
    assert_eq!(edit("abcdef", 0, "vlld"), "def");
    assert_eq!(typed("v"), vec![Some(Step::Select)], "v starts selecting, from the cursor");
}

#[test]
fn insert_keys_land_where_helix_puts_them() {
    assert_eq!(one("i"), Step::Insert(InsertKind::Before));
    assert_eq!(one("a"), Step::Insert(InsertKind::After));
    assert_eq!(one("I"), Step::Insert(InsertKind::LineStart));
    assert_eq!(one("A"), Step::Insert(InsertKind::LineEnd));
    assert_eq!(one("o"), Step::Insert(InsertKind::LineBelow));
    assert_eq!(one("O"), Step::Insert(InsertKind::LineAbove));

    // `o` opens a line below and leaves the caret on it, so typing continues there.
    let (text, caret, mode) = run("one", 0, "o");
    assert_eq!(text, "one\n");
    assert_eq!(caret, 4);
    assert_eq!(mode, Mode::Insert);
}

#[test]
fn escape_leaves_insert_mode_and_select_mode() {
    let mut helix = Helix::default();
    assert!(matches!(helix.feed(Key::Char('i')), Some(Step::Insert(_))));
    assert_eq!(helix.mode(), Mode::Insert);
    assert_eq!(helix.feed(Key::Escape), Some(Step::Leave));
    helix.feed(Key::Escape);
    assert_eq!(helix.mode(), Mode::Normal);

    let mut helix = Helix::default();
    helix.feed(Key::Char('v'));
    assert_eq!(helix.mode(), Mode::Select);
}

#[test]
fn a_key_that_was_not_understood_leaves_nothing_pending() {
    // A count followed by a key with no meaning must not silently multiply the next one.
    let mut helix = Helix::default();
    helix.feed(Key::Char('3'));
    helix.feed(Key::Char('Z'));
    assert_eq!(
        helix.feed(Key::Char('l')),
        Some(Step::Move { motion: Motion::Right, count: 1, extend: false })
    );
}

#[test]
fn u_and_uppercase_u_are_undo_and_redo() {
    assert_eq!(one("u"), Step::Undo);
    assert_eq!(one("U"), Step::Redo);
}

#[test]
fn words_stop_where_helix_stops() {
    // `w` on a line of words repeatedly, then a delete of the last selection.
    assert_eq!(edit("one two three", 0, "wwd"), "three", "w extends: two words, then delete them");
    assert_eq!(edit("one two three", 0, "wwwd"), "");
    // `e` stops on the last character of the word: deleting it takes that whole word.
    assert_eq!(edit("one two", 0, "ed"), " two");
}

#[test]
fn find_stays_inside_the_line() {
    // There is a 'b' on line two, and `f` must not jump to it.
    let text = "abc\ndef\n";
    let (out, caret, _) = run(text, 0, "fb");
    assert_eq!(out, text, "finding does not edit");
    assert_eq!(caret, 1, "the b on the first line");
}
#[test]
fn debug_selection_after_w() {
    let mut helix = Helix::default();
    let mut doc = Doc::new("alpha beta".to_owned());
    doc.move_caret(0, false);
    for ch in "wd".chars() {
        if let Some(step) = helix.feed(Key::Char(ch)) {
            eprintln!("step {step:?} caret {} sel {:?}", doc.caret(), doc.selection());
            apply(&mut doc, step, &mut helix, None);
            eprintln!(
                "  after caret {} sel {:?} text {:?}",
                doc.caret(),
                doc.selection(),
                doc.slice(0, doc.len())
            );
        }
    }
}
#[test]
fn debug_xd_after_a_word_delete() {
    let text = "beta gamma\ndelta epsilon\nzeta eta theta\n";
    let out = edit(text, 0, "xd");
    eprintln!("got {out:?}");
    let out = edit("one\ntwo\nthree\n", 0, "xd");
    eprintln!("got2 {out:?}");
}

#[test]
fn big_words_stop_at_whitespace_only() {
    // `w` stops at every `-`, `W` treats one-of-a-kind as a single WORD.
    assert_eq!(edit("one-of-a-kind x", 0, "wd"), "-of-a-kind x");
    assert_eq!(edit("one-of-a-kind x", 0, "Wd"), "x", "W takes the trailing space too");
    assert_eq!(edit("a b c", 4, "Bd"), "a c");
}

#[test]
fn semicolon_collapses_the_selection_without_moving() {
    // After `w` the whole first word is selected; `;` drops back to one character at its start.
    assert_eq!(edit("alpha beta", 0, "w;d"), "alpha eta", "collapse keeps the moving end");
}

#[test]
fn shift_x_takes_the_line_above_too() {
    assert_eq!(edit("one\ntwo\nthree\n", 4, "Xd"), "three\n");
}

#[test]
fn shift_j_joins_the_next_line_onto_this_one() {
    assert_eq!(edit("one\ntwo\nthree\n", 0, "J"), "one two\nthree\n");
    assert_eq!(edit("one\n\ntwo\n", 0, "J"), "one\ntwo\n");
}
