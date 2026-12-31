//! `Alt-.` has something to repeat only after a motion hx registers, and it keeps that motion.

use super::{last, remember, remember_step};
use crate::app::helix::{Motion, Step};
use crate::configure::plain::session::PlainSession;

fn find(target: char, forward: bool) -> Motion {
    Motion::Find { target, forward, till: false }
}

#[test]
fn a_fresh_editor_has_no_motion_to_repeat() {
    let session = PlainSession::default();
    assert!(last(&session).is_none());
}

#[test]
fn a_find_is_kept_with_the_count_and_the_mode_it_ran_in() {
    let mut session = PlainSession::default();
    let step = Step::Extend { motion: find('.', true), count: 3 };
    remember_step(&mut session, &step);
    let kept = last(&session).expect("the find was just kept");
    assert_eq!(kept.motion, find('.', true));
    assert_eq!(kept.count, 3);
    assert!(kept.extend);
}

#[test]
fn a_word_move_is_not_repeatable() {
    let mut session = PlainSession::default();
    let step = Step::Move { motion: Motion::WordNext, count: 1 };
    remember_step(&mut session, &step);
    assert!(last(&session).is_none());
}

#[test]
fn an_edit_is_not_a_motion() {
    let mut session = PlainSession::default();
    remember_step(&mut session, &Step::Delete);
    assert!(last(&session).is_none());
}

#[test]
fn a_repeat_keeps_the_motion_it_ran() {
    let mut session = PlainSession::default();
    remember(&mut session, find(',', false), 2, false);
    let before = last(&session).expect("the motion was just stored");
    remember(&mut session, before.motion, before.count, before.extend);
    let after = last(&session).expect("hx keeps the motion after a repeat");
    assert_eq!(after.motion, find(',', false));
    assert_eq!(after.count, 2);
}
