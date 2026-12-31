//! `s` turns every match inside the selection into a selection of its own, `S` cuts on a pattern,
//! and `K` / `A-K` filter the selections by their own text — all on hx's regular expressions.
use super::super::doc::Doc;
use super::super::helix::{Helix, Range};
use super::super::helix_select::{self, Keys};

fn opened(text: &str) -> (crate::configure::plain::session::PlainSession, Doc, Helix) {
    let session = crate::configure::plain::session::PlainSession::default();
    let mut helix = Helix::default();
    helix.range = Range::new(0, text.len());
    (session, Doc::new(text.to_owned()), helix)
}

/// One keystroke batch, the shape a frame hands the prompt.
fn press(
    session: &mut crate::configure::plain::session::PlainSession, doc: &mut Doc, helix: &mut Helix,
    chars: &[char], enter: bool, escape: bool, remove: bool,
) {
    let keys = Keys { chars, enter, backspace: false, escape, split_newline: false };
    helix_select::keys(session, doc, helix, &keys, remove);
}

fn run(
    session: &mut crate::configure::plain::session::PlainSession, doc: &mut Doc, helix: &mut Helix,
    pattern: &str,
) {
    press(session, doc, helix, &['s'], false, false, false);
    press(session, doc, helix, &pattern.chars().collect::<Vec<_>>(), false, false, false);
    press(session, doc, helix, &[], true, false, false);
}

fn kept(helix: &Helix) -> Vec<(usize, usize)> {
    let mut spans = vec![(helix.range.from(), helix.range.to())];
    spans.extend(helix.others.iter().map(|r| (r.from(), r.to())));
    spans
}

#[test]
fn every_match_inside_the_selection_becomes_one() {
    let (mut session, mut doc, mut helix) = opened("a b a b\n");
    run(&mut session, &mut doc, &mut helix, "a");
    assert_eq!(kept(&helix), [(0, 1), (4, 5)], "both `a`s, left to right");
}

#[test]
fn an_uppercase_letter_makes_it_case_sensitive() {
    let (mut session, mut doc, mut helix) = opened("aAa\n");
    run(&mut session, &mut doc, &mut helix, "A");
    assert_eq!(kept(&helix), [(1, 2)], "only the capital matches, like hx's smart case");
}

#[test]
fn the_pattern_is_a_regular_expression() {
    let (mut session, mut doc, mut helix) = opened("a1 b22\n");
    run(&mut session, &mut doc, &mut helix, "[0-9]+");
    assert_eq!(kept(&helix), [(1, 2), (4, 6)], "hx compiles the pattern; digits here");
}

#[test]
fn matches_never_overlap() {
    let (mut session, mut doc, mut helix) = opened("aaaa\n");
    run(&mut session, &mut doc, &mut helix, "aa");
    assert_eq!(kept(&helix), [(0, 2), (2, 4)]);
}

#[test]
fn the_prompt_shows_the_pattern_and_escape_closes_it() {
    let (mut session, mut doc, mut helix) = opened("a b a b\n");
    press(&mut session, &mut doc, &mut helix, &['s'], false, false, false);
    assert_eq!(helix_select::line(&session).as_deref(), Some("select:"));
    press(&mut session, &mut doc, &mut helix, &['a'], false, false, false);
    assert_eq!(helix_select::line(&session).as_deref(), Some("select:a"));
    press(&mut session, &mut doc, &mut helix, &[], false, true, false);
    assert_eq!(helix_select::line(&session), None, "escape closed the prompt");
    assert_eq!(
        kept(&helix),
        [(0, 8)],
        "and put back the selection the prompt opened on, as hx's snapshot does"
    );
}

#[test]
fn a_pattern_that_matches_nothing_leaves_the_selection_alone() {
    let (mut session, mut doc, mut helix) = opened("a b a b\n");
    helix.range = Range::new(0, 3);
    run(&mut session, &mut doc, &mut helix, "zzz");
    assert_eq!(kept(&helix), [(0, 3)]);
}

#[test]
fn a_broken_pattern_keeps_the_selection_and_says_why() {
    let (mut session, mut doc, mut helix) = opened("a b a b\n");
    press(&mut session, &mut doc, &mut helix, &['s'], false, false, false);
    press(&mut session, &mut doc, &mut helix, &['['], false, false, false);
    assert_eq!(kept(&helix), [(0, 8)], "an invalid regex changes nothing");
}

/// Three cursors on the opening letters of `one`, `two`, `three`.
fn three_cursors() -> (crate::configure::plain::session::PlainSession, Doc, Helix) {
    let session = crate::configure::plain::session::PlainSession::default();
    let mut helix = Helix::default();
    helix.range = Range::new(0, 1);
    helix.others = vec![Range::new(4, 5), Range::new(8, 9)];
    (session, Doc::new(String::from("one\ntwo\nthree\n")), helix)
}

#[test]
fn keep_leaves_the_selections_whose_text_matches() {
    let (mut session, mut doc, mut helix) = three_cursors();
    press(&mut session, &mut doc, &mut helix, &['K'], false, false, false);
    assert_eq!(helix_select::line(&session).as_deref(), Some("keep:"));
    press(&mut session, &mut doc, &mut helix, &['t'], false, false, false);
    press(&mut session, &mut doc, &mut helix, &[], true, false, false);
    assert_eq!(kept(&helix), [(4, 5), (8, 9)], "the two `t`s stayed");
}

#[test]
fn remove_drops_the_selections_whose_text_matches() {
    let (mut session, mut doc, mut helix) = three_cursors();
    press(&mut session, &mut doc, &mut helix, &[], false, false, true);
    assert_eq!(helix_select::line(&session).as_deref(), Some("remove:"));
    press(&mut session, &mut doc, &mut helix, &['t'], false, false, false);
    press(&mut session, &mut doc, &mut helix, &[], true, false, false);
    assert_eq!(kept(&helix), [(0, 1)], "only the `o` is left");
}

#[test]
fn a_filter_that_keeps_nothing_leaves_the_selections_alone() {
    let (mut session, mut doc, mut helix) = three_cursors();
    press(&mut session, &mut doc, &mut helix, &['K'], false, false, false);
    press(&mut session, &mut doc, &mut helix, &['z'], false, false, false);
    press(&mut session, &mut doc, &mut helix, &[], true, false, false);
    assert_eq!(
        kept(&helix),
        [(0, 1), (4, 5), (8, 9)],
        "hx says no selections remaining; the selection is left as it was"
    );
}

#[test]
fn split_makes_one_selection_per_match() {
    let (mut session, mut doc, mut helix) = opened("aa\nbb\ncc\n");
    press(&mut session, &mut doc, &mut helix, &['S'], false, false, false);
    assert_eq!(helix_select::line(&session).as_deref(), Some("split:"));
    press(&mut session, &mut doc, &mut helix, &['\\', 'n'], false, false, false);
    press(&mut session, &mut doc, &mut helix, &[], true, false, false);
    assert_eq!(
        kept(&helix),
        [(0, 2), (3, 5), (6, 8)],
        "splitting on `\\n` leaves one selection per line, the newline in none of them"
    );
}

#[test]
fn an_empty_split_pattern_changes_nothing() {
    let (mut session, mut doc, mut helix) = opened("aa\nbb\n");
    press(&mut session, &mut doc, &mut helix, &['S'], false, false, false);
    press(&mut session, &mut doc, &mut helix, &[], true, false, false);
    assert_eq!(kept(&helix), [(0, 6)], "hx's raw_regex_prompt returns early on an empty pattern");
}

#[test]
fn alt_s_splits_on_the_lines_without_a_prompt() {
    let (mut session, mut doc, mut helix) = opened("aa\nbb\n");
    let keys =
        Keys { chars: &[], enter: false, backspace: false, escape: false, split_newline: true };
    helix_select::keys(&mut session, &mut doc, &mut helix, &keys, false);
    assert_eq!(kept(&helix), [(0, 2), (3, 5)], "one per line, newline left out");
    assert_eq!(helix_select::line(&session), None, "no prompt was opened");
}
