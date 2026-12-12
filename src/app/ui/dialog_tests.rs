//! The flag that says a native dialog is on screen.

use super::*;

/// One test at a time: every case here reads or moves a flag the whole process shares.
fn alone() -> std::sync::MutexGuard<'static, ()> {
    TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[test]
fn the_flag_is_up_only_while_the_guard_lives() {
    let _alone = alone();
    assert!(!is_open(), "no dialog is up in a fresh process");
    {
        let _native = Native::open();
        assert!(is_open(), "the guard is bound, so the window is waiting on a person");
    }
    assert!(!is_open(), "dropping the guard — the dialog closed, however it closed — clears it");
}

#[test]
fn two_dialogs_in_a_row_never_leave_the_flag_up() {
    let _alone = alone();
    for _ in 0..2 {
        let _native = Native::open();
        assert!(is_open());
    }
    assert!(!is_open());
}
