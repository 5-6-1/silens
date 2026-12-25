//! Whether a native dialog is up, and the one guard that says so.
//!
//! `rfd` opens a real Windows dialog and blocks the frame loop that called it, which is correct:
//! the dialog is modal, and a modal dialog that lets the app behind it run is not a dialog. The
//! price is that nothing on that frame will ever answer the control channel, so a `--cmd` issued
//! while the dialog is up used to sit for the channel's full 20 seconds and then come back with
//! "the window did not answer" — which reads as "the app is stuck" when it is in fact asking the
//! reader a question.
//!
//! This flag is the smallest honest fix: the window records that it is waiting on a person, and
//! the channel answers from its own thread instead of forwarding the request. Moving the dialog
//! onto its own thread would keep the app live, but on Windows the dialog would no longer own the
//! window that opened it — it would float behind it and the reader could type into the file the
//! dialog is about. That trade is worse than a sentence that says "answer the dialog first".

use std::sync::atomic::{AtomicBool, Ordering};

/// Set for exactly as long as a native dialog is on screen.
static OPEN: AtomicBool = AtomicBool::new(false);

/// Keep the flag up until this guard is dropped.
///
/// Bind it to a name (`let _native = Native::open();`) or it is dropped at once and says nothing.
pub(crate) struct Native {
    _private: (),
}

impl Native {
    pub(crate) fn open() -> Self {
        OPEN.store(true, Ordering::SeqCst);
        Self { _private: () }
    }
}

impl Drop for Native {
    fn drop(&mut self) {
        OPEN.store(false, Ordering::SeqCst);
    }
}

/// Whether the window is waiting on a person right now.
pub(crate) fn is_open() -> bool {
    OPEN.load(Ordering::SeqCst)
}

/// The flag is process-wide, so tests that read it must not run beside tests that set it.
#[cfg(test)]
pub(crate) static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
#[path = "dialog_tests.rs"]
mod tests;
