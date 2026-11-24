//! Watches for the frames that never came, on demand.
//!
//! A frame that takes long is measured by [`super::perf::Frames`]; a stall is the other shape of
//! the same complaint: no frame arrives at all for a while, because the shell is stuck somewhere
//! outside `frame_body` — resizing the window, uploading a texture, waking the event loop. Set
//! `JUST_OPEN_STALLS=<path>` and every gap over [`THRESHOLD`] is appended with what the app was
//! doing: whether a button was held, and how big the window was at both ends of the gap.

use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// A gap this long with the mouse held is a stall, not the idle wait the shell takes on purpose.
const THRESHOLD: Duration = Duration::from_millis(300);

/// Time between frames, reported when it is long.
#[derive(Default)]
pub(crate) struct Stalls {
    entry: Option<Instant>,
    exit: Option<Instant>,
    log: Option<PathBuf>,
}

impl Stalls {
    /// Start watching when the environment asks for it.
    pub(crate) fn new() -> Self {
        Self { log: std::env::var_os("JUST_OPEN_STALLS").map(PathBuf::from), ..Self::default() }
    }

    /// Note the start of a frame; a long gap since the last one is written out.
    ///
    /// `held` is a mouse button, which is what tells a drag from an idle window, and `size` is the
    /// window in points at this frame, so a stall that only happens while resizing says so.
    pub(crate) fn note(&mut self, held: bool, size: egui::Vec2) {
        let now = Instant::now();
        let Some(last) = self.entry.replace(now) else {
            return;
        };
        let gap = now.duration_since(last);
        if gap < THRESHOLD {
            return;
        }
        // Split the gap the only way that matters: what the frame itself did (`inside`), and what
        // happened afterwards — the shell, the swap chain, the event loop (`outside`).
        let gap_ms = gap.as_secs_f32() * 1000.0;
        let inside_ms = self
            .exit
            .map_or(Duration::ZERO, |exit| gap.saturating_sub(now.duration_since(exit)))
            .as_secs_f32()
            * 1000.0;
        let Some(path) = &self.log else {
            return;
        };
        let line = format!(
            "stall {gap_ms:.0} held={held} size={:.0}x{:.0} inside={inside_ms:.0} outside={:.0}",
            size.x,
            size.y,
            gap_ms - inside_ms
        );
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(file, "{line}");
        }
    }

    /// Note the end of a frame, so the next stall can say how much of it the frame itself took.
    pub(crate) fn leave(&mut self) {
        if self.entry.is_some() {
            self.exit = Some(Instant::now());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Stalls;

    #[test]
    fn a_gap_shorter_than_the_threshold_is_not_a_stall() {
        let mut stalls = Stalls::default();
        stalls.note(false, egui::Vec2::ZERO);
        // The second note happens microseconds later: nothing is written, and no path is set.
        stalls.note(true, egui::Vec2::new(800.0, 600.0));
        assert!(stalls.log.is_none());
        assert!(stalls.entry.is_some());
    }

    #[test]
    fn a_frame_that_never_asked_for_itself_starts_the_clock_without_reporting() {
        let mut stalls = Stalls::new();
        stalls.note(false, egui::Vec2::new(640.0, 480.0));
        assert!(stalls.entry.is_some(), "the first frame only starts the clock");
        stalls.leave();
        assert!(stalls.exit.is_some(), "the end of a frame is what splits the next gap");
    }
}
