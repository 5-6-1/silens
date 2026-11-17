//! `s` turns each literal match inside the selection into a selection of its own, and `K` / `A-K`
//! filter the selections by their own text.
use super::super::doc::Doc;
use super::super::helix::{Helix, Range};
use super::super::helix_select::{self, Keys};

fn opened(text: &str) -> (egui::Context, Doc, Helix) {
    let ctx = egui::Context::default();
    let mut helix = Helix::default();
    helix.range = Range::new(0, text.len());
    (ctx, Doc::new(text.to_owned()), helix)
}

/// One keystroke batch, the shape a frame hands the prompt.
fn press(
    ctx: &egui::Context, doc: &mut Doc, helix: &mut Helix, chars: &[char], enter: bool,
    escape: bool, remove: bool,
) {
    let keys = Keys { chars, enter, backspace: false, escape };
    helix_select::keys(ctx, doc, helix, &keys, remove);
}

fn run(ctx: &egui::Context, doc: &mut Doc, helix: &mut Helix, pattern: &str) {
    press(ctx, doc, helix, &['s'], false, false, false);
    press(ctx, doc, helix, &pattern.chars().collect::<Vec<_>>(), false, false, false);
    press(ctx, doc, helix, &[], true, false, false);
}

#[test]
fn every_match_inside_the_selection_becomes_one() {
    let (ctx, mut doc, mut helix) = opened("a b a b\n");
    run(&ctx, &mut doc, &mut helix, "a");
    assert_eq!((helix.range.from(), helix.range.to()), (0, 1), "the first match");
    let rest: Vec<_> = helix.others.iter().map(|r| (r.from(), r.to())).collect();
    assert_eq!(rest, [(4, 5)], "the only other `a`, left to right");
}

#[test]
fn an_uppercase_letter_makes_it_case_sensitive() {
    let (ctx, mut doc, mut helix) = opened("aAa\n");
    run(&ctx, &mut doc, &mut helix, "A");
    assert_eq!((helix.range.from(), helix.range.to()), (1, 2), "only the capital matches");
    assert!(helix.others.is_empty(), "and nothing else was selected");
}

#[test]
fn matches_never_overlap() {
    let (ctx, mut doc, mut helix) = opened("aaaa\n");
    run(&ctx, &mut doc, &mut helix, "aa");
    let mut spans: Vec<_> = helix.others.iter().map(|r| (r.from(), r.to())).collect();
    spans.insert(0, (helix.range.from(), helix.range.to()));
    assert_eq!(spans, [(0, 2), (2, 4)]);
}

#[test]
fn the_prompt_shows_the_pattern_and_escape_closes_it() {
    let (ctx, mut doc, mut helix) = opened("a b a b\n");
    press(&ctx, &mut doc, &mut helix, &['s'], false, false, false);
    assert_eq!(helix_select::line(&ctx).as_deref(), Some("select:"));
    press(&ctx, &mut doc, &mut helix, &['a'], false, false, false);
    assert_eq!(helix_select::line(&ctx).as_deref(), Some("select:a"));
    press(&ctx, &mut doc, &mut helix, &[], false, true, false);
    assert_eq!(helix_select::line(&ctx), None, "escape closed the prompt");
    assert!(helix.others.is_empty(), "and nothing was selected");
}

#[test]
fn a_pattern_that_matches_nothing_leaves_the_selection_alone() {
    let (ctx, mut doc, mut helix) = opened("a b a b\n");
    helix.range = Range::new(0, 3);
    run(&ctx, &mut doc, &mut helix, "zzz");
    assert_eq!((helix.range.from(), helix.range.to()), (0, 3));
    assert!(helix.others.is_empty());
}

/// Three cursors on the three opening letters of `one`, `two`, `three`.
fn three_cursors() -> (egui::Context, Doc, Helix) {
    let ctx = egui::Context::default();
    let mut helix = Helix::default();
    helix.range = Range::new(0, 1);
    helix.others = vec![Range::new(4, 5), Range::new(8, 9)];
    (ctx, Doc::new(String::from("one\ntwo\nthree\n")), helix)
}

fn kept(helix: &Helix) -> Vec<(usize, usize)> {
    let mut spans = vec![(helix.range.from(), helix.range.to())];
    spans.extend(helix.others.iter().map(|r| (r.from(), r.to())));
    spans
}

#[test]
fn keep_leaves_the_selections_whose_text_matches() {
    let (ctx, mut doc, mut helix) = three_cursors();
    press(&ctx, &mut doc, &mut helix, &['K'], false, false, false);
    assert_eq!(helix_select::line(&ctx).as_deref(), Some("keep:"));
    press(&ctx, &mut doc, &mut helix, &['t'], false, false, false);
    press(&ctx, &mut doc, &mut helix, &[], true, false, false);
    assert_eq!(kept(&helix), [(4, 5), (8, 9)], "the two `t`s stayed");
}

#[test]
fn remove_drops_the_selections_whose_text_matches() {
    let (ctx, mut doc, mut helix) = three_cursors();
    press(&ctx, &mut doc, &mut helix, &[], false, false, true);
    assert_eq!(helix_select::line(&ctx).as_deref(), Some("remove:"));
    press(&ctx, &mut doc, &mut helix, &['t'], false, false, false);
    press(&ctx, &mut doc, &mut helix, &[], true, false, false);
    assert_eq!(kept(&helix), [(0, 1)], "only the `o` is left");
}

#[test]
fn a_filter_that_keeps_nothing_leaves_the_primary_alone() {
    let (ctx, mut doc, mut helix) = three_cursors();
    press(&ctx, &mut doc, &mut helix, &['K'], false, false, false);
    press(&ctx, &mut doc, &mut helix, &['z'], false, false, false);
    press(&ctx, &mut doc, &mut helix, &[], true, false, false);
    assert_eq!(kept(&helix), [(0, 1), (4, 5), (8, 9)], "hx says nothing is left; we keep all");
}

#[test]
fn split_makes_one_selection_per_line() {
    let (ctx, mut doc, mut helix) = opened("aa\nbb\ncc\n");
    press(&ctx, &mut doc, &mut helix, &['S'], false, false, false);
    assert_eq!(helix_select::line(&ctx).as_deref(), Some("split:"));
    press(&ctx, &mut doc, &mut helix, &[], true, false, false);
    assert_eq!(kept(&helix), [(0, 2), (3, 5), (6, 8)], "one per line, newline left out");
}

#[test]
fn split_takes_its_own_separator() {
    let (ctx, mut doc, mut helix) = opened("ab\nab\n");
    press(&ctx, &mut doc, &mut helix, &['S'], false, false, false);
    press(&ctx, &mut doc, &mut helix, &['b'], false, false, false);
    press(&ctx, &mut doc, &mut helix, &[], true, false, false);
    assert_eq!(kept(&helix), [(0, 1), (2, 4), (5, 6)], "`a`, `\\na`, `\\na`");
}
