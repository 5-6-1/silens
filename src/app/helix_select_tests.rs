//! `s` turns each literal match inside the selection into a selection of its own.
use super::super::doc::Doc;
use super::super::helix::{Helix, Range};
use super::super::helix_select;

fn opened(text: &str) -> (egui::Context, Doc, Helix) {
    let ctx = egui::Context::default();
    let mut helix = Helix::default();
    helix.range = Range::new(0, text.len());
    (ctx, Doc::new(text.to_owned()), helix)
}

fn run(ctx: &egui::Context, doc: &mut Doc, helix: &mut Helix, pattern: &str) {
    helix_select::keys(ctx, doc, helix, &['s'], false, false, false);
    helix_select::keys(ctx, doc, helix, &pattern.chars().collect::<Vec<_>>(), false, false, false);
    helix_select::keys(ctx, doc, helix, &[], true, false, false);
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
    helix_select::keys(&ctx, &mut doc, &mut helix, &['s'], false, false, false);
    assert_eq!(helix_select::line(&ctx).as_deref(), Some("select:"));
    helix_select::keys(&ctx, &mut doc, &mut helix, &['a'], false, false, false);
    assert_eq!(helix_select::line(&ctx).as_deref(), Some("select:a"));
    helix_select::keys(&ctx, &mut doc, &mut helix, &[], false, false, true);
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
