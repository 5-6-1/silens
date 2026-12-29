//! Workspace history hints live in the plain session lent for the frame, not in egui's temp store.

use super::{modal_key_is_claimed, request_modal_history, take_modal_history};
use crate::configure::plain::session::{self, PlainSession};

#[test]
fn claims_and_requests_are_session_state_that_does_not_leak_across_tabs() {
    let ctx = egui::Context::default();
    let first = PlainSession { claims_undo: true, ..PlainSession::default() };
    session::install(&ctx, first);
    assert!(modal_key_is_claimed(&ctx, true));
    assert!(!modal_key_is_claimed(&ctx, false));

    request_modal_history(&ctx, true);
    assert_eq!(take_modal_history(&ctx), Some(true), "the request is taken once");
    assert_eq!(take_modal_history(&ctx), None);

    // Installing another tab's session replaces both the claims and any unconsumed request.
    request_modal_history(&ctx, false);
    let second = PlainSession::default();
    session::install(&ctx, second);
    assert!(!modal_key_is_claimed(&ctx, true));
    assert_eq!(take_modal_history(&ctx), None, "the previous tab's request is gone");

    let taken = session::take(&ctx).expect("the second session is installed");
    assert!(!taken.claims_undo);
    assert_eq!(taken.history_request, None);
}
