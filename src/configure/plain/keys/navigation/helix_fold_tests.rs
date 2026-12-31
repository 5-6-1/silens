//! `z c` / `z o` / `z a` / `z M` / `z R` reach the tab as one parked request.

use super::*;

use crate::app::edit::doc::Doc;

#[test]
fn a_fold_key_is_parked_for_the_frame_that_owns_the_tab() {
    let mut session = crate::configure::plain::session::PlainSession::default();
    assert_eq!(take(&mut session), None, "nothing is parked yet");
    request(&mut session, FoldOp::Toggle);
    assert_eq!(take(&mut session), Some(FoldOp::Toggle));
    assert_eq!(take(&mut session), None, "the take consumed it");
}

#[test]
fn the_second_key_of_z_is_read_as_the_fold_it_names() {
    use crate::configure::plain::keys::helix_pending::view_step;
    use crate::configure::plain::keys::helix_step::Step;
    for (key, want) in [
        ('c', FoldOp::Close),
        ('o', FoldOp::Open),
        ('a', FoldOp::Toggle),
        ('M', FoldOp::All),
        ('R', FoldOp::None),
    ] {
        assert_eq!(view_step(key), Step::Fold(want), "z {key}");
    }
    assert_eq!(view_step('j'), Step::ScrollView(1), "z j still scrolls");
}

#[test]
fn folding_every_block_hides_the_outermost_ones_only() {
    // One function holding a nested block, and a second function beside it.
    let text = "fn a() {\n    if x {\n        y();\n    }\n}\nfn b() {\n    z();\n}\n";
    let doc = Doc::new(text.to_owned());
    let mut folds = crate::app::edit::folds::Folds::default();
    folds.fold_every_block(&doc, 8);
    assert_eq!(folds.pairs(), vec![(0, 5), (5, 8)], "one row per top-level block");
    assert!(folds.is_header(0) && folds.is_header(5));
    assert_eq!(folds.at(0).hidden(), 4, "rows 1..4 go, the closing brace with the body");
}

#[test]
fn collapsing_everything_gives_the_readers_own_folds_back_when_opened() {
    let text = "fn a() {\n    if x {\n        y();\n    }\n}\n";
    let doc = Doc::new(text.to_owned());
    let mut folds = crate::app::edit::folds::Folds::default();
    folds.fold(1, 3);
    folds.fold_every_block(&doc, 5);
    assert_eq!(folds.pairs(), vec![(0, 5), (1, 3)], "the inner fold is remembered");
    assert_eq!(folds.len(), 1, "but only the outer one hides rows");
    folds.clear();
    assert!(folds.is_empty());
}
