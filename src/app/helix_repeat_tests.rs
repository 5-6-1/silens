//! `Alt-.` has something to repeat only after a motion hx registers, and it keeps that motion.

use super::{last, remember, remember_step};
use crate::app::helix::{Motion, Step};

fn find(target: char, forward: bool) -> Motion {
    Motion::Find { target, forward, till: false }
}

#[test]
fn a_fresh_editor_has_no_motion_to_repeat() {
    let ctx = egui::Context::default();
    assert!(last(&ctx).is_none());
}

#[test]
fn a_find_is_kept_with_the_count_and_the_mode_it_ran_in() {
    let ctx = egui::Context::default();
    let step = Step::Extend { motion: find('.', true), count: 3 };
    remember_step(&ctx, &step);
    let kept = last(&ctx).expect("the find was just kept");
    assert_eq!(kept.motion, find('.', true));
    assert_eq!(kept.count, 3);
    assert!(kept.extend);
}

#[test]
fn a_word_move_is_not_repeatable() {
    let ctx = egui::Context::default();
    let step = Step::Move { motion: Motion::WordNext, count: 1 };
    remember_step(&ctx, &step);
    assert!(last(&ctx).is_none());
}

#[test]
fn an_edit_is_not_a_motion() {
    let ctx = egui::Context::default();
    remember_step(&ctx, &Step::Delete);
    assert!(last(&ctx).is_none());
}

#[test]
fn a_repeat_keeps_the_motion_it_ran() {
    let ctx = egui::Context::default();
    remember(&ctx, find(',', false), 2, false);
    let before = last(&ctx).expect("the motion was just stored");
    remember(&ctx, before.motion, before.count, before.extend);
    let after = last(&ctx).expect("hx keeps the motion after a repeat");
    assert_eq!(after.motion, find(',', false));
    assert_eq!(after.count, 2);
}
