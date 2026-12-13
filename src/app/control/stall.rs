//! Watches for the frames that never came.
//!
//! A frame that takes long is measured by [`super::perf::Frames`]; a stall is the other shape of
//! the same complaint: no frame arrives at all for a while, because the shell is stuck somewhere
//! outside `frame_body` — presenting, resizing the window, waking the event loop. A gap over
//! [`THRESHOLD`] is appended to `%TEMP%\just-open-stalls.log` with what the app was doing: was a
//! button held, how big the window was, how many frames were painted and how many size changes
//! arrived while it lasted. `JUST_OPEN_STALLS=off` turns it off; any other value is the file.
//!
//! A gap only counts while the window's size is changing — while an edge is dragged, or within
//! [`RESIZE_GRACE`] of any size change (a maximize is a size change nobody dragged). An idle window
//! does not ask for frames, so the gap from the last frame of the previous drag to the first frame
//! of the next one is five seconds of nothing happening — useful to report only as noise, and it
//! was mistaken for a freeze twice before this gate existed.

use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// A gap this long with the mouse held is a stall, not the idle wait the shell takes on purpose.
const THRESHOLD: Duration = Duration::from_millis(300);

/// How long after a size change a gap still counts as caused by it.
///
/// A swap chain is rebuilt on the frame after the change, and the shell may take one more frame to
/// present it: two of those at a 60 Hz budget leaves this much slack before the change stops
/// explaining a gap.
const RESIZE_GRACE: Duration = Duration::from_millis(1500);

/// Time between frames, reported when it is long.
#[derive(Default)]
pub(crate) struct Stalls {
    entry: Option<Instant>,
    exit: Option<Instant>,
    log: Option<PathBuf>,
    /// Frames painted since the last report, so a gap can say whether the thread was busy.
    paints: u64,
    /// Size changes since the last report, so a gap can say it happened during a drag.
    moved: u64,
    /// Whether the previous frame ended inside the window manager's resize loop.
    moving: bool,
    /// When the window last changed size, whatever caused it.
    ///
    /// `moving` covers only a drag on our own edges. A maximize or a restore is a size change the
    /// reader did not drag either, and the stall it can cause — a swap chain rebuilt for a much
    /// larger surface — went unreported because no edge was held while it happened.
    last_move: Option<Instant>,
    /// How long the previous frame's own drawing took, and what eframe measured as its CPU time.
    ///
    /// A gap whose `ui` is milliseconds but whose `outside` is seconds says the thread was not
    /// working on our frame at all; a gap whose `cpu` is large says the cost was in the pipeline.
    ui_ms: f32,
    cpu_ms: Option<f32>,
}

impl Stalls {
    /// Start watching. On by default: a stall is worth a line on disk, and a line only appears
    /// when one happened.
    pub(crate) fn new() -> Self {
        Self { log: chosen_path(), ..Self::default() }
    }

    /// Note the start of a frame; a long gap since the last one is written out.
    ///
    /// `held` is a mouse button, which is what tells a drag from an idle window, and `size` is the
    /// window in points at this frame, so a stall that only happens while resizing says so.
    pub(crate) fn note(&mut self, held: bool, moving: bool, size: egui::Vec2) {
        let now = Instant::now();
        let Some(last) = self.entry.replace(now) else {
            self.moving = moving;
            return;
        };
        let painted = std::mem::take(&mut self.paints);
        let moved = std::mem::take(&mut self.moved);
        let gap = now.duration_since(last);
        let was_moving = std::mem::replace(&mut self.moving, moving);
        let resized = was_moving
            || moving
            || self.last_move.is_some_and(|at| now.duration_since(at) < RESIZE_GRACE);
        // Outside a resize, a long gap is the app waiting on purpose: nothing is owed, so nothing
        // is late.
        if gap < THRESHOLD || !resized {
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
            "{stamp} stall {gap_ms:.0} held={held} size={:.0}x{:.0} inside={inside_ms:.0} outside={:.0} \
             paints={painted} moved={moved} ui={:.0} cpu={}",
            size.x,
            size.y,
            gap_ms - inside_ms,
            self.ui_ms,
            self.cpu_ms.map_or_else(|| "?".to_owned(), |cpu| format!("{cpu:.0}")),
            // The same clock the window-edge trace uses, so a stall can be placed between two
            // resize messages instead of guessed at.
            stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_millis()),
        );
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(file, "{line}");
        }
    }

    /// Note the end of a frame, so the next stall can say how much of it the frame itself took.
    pub(crate) fn leave(&mut self, ui_ms: f32, cpu_ms: Option<f32>) {
        if self.entry.is_some() {
            self.exit = Some(Instant::now());
            self.paints += 1;
            self.ui_ms = ui_ms;
            self.cpu_ms = cpu_ms;
        }
    }

    /// Note a change of window size, so a stall can say whether the window was being dragged.
    pub(crate) fn moved(&mut self) {
        self.moved += 1;
        self.last_move = Some(Instant::now());
    }
}

/// Where stalls go: `%TEMP%\just-open-stalls.log` unless the environment says otherwise.
fn chosen_path() -> Option<PathBuf> {
    match std::env::var_os("JUST_OPEN_STALLS") {
        Some(value) if value == "off" => None,
        Some(value) if value == "on" => Some(default_path()),
        Some(value) => Some(PathBuf::from(value)),
        None => Some(default_path()),
    }
}

fn default_path() -> PathBuf {
    std::env::temp_dir().join("just-open-stalls.log")
}

#[cfg(test)]
mod tests {
    use super::Stalls;

    #[test]
    fn a_gap_shorter_than_the_threshold_is_not_a_stall() {
        let mut stalls = Stalls::default();
        stalls.note(false, false, egui::Vec2::ZERO);
        // The second note happens microseconds later: nothing is written, and no path is set.
        stalls.note(true, true, egui::Vec2::new(800.0, 600.0));
        assert!(stalls.log.is_none());
        assert!(stalls.entry.is_some());
    }

    #[test]
    fn a_frame_that_never_asked_for_itself_starts_the_clock_without_reporting() {
        let mut stalls = Stalls::new();
        stalls.note(false, false, egui::Vec2::new(640.0, 480.0));
        assert!(stalls.entry.is_some(), "the first frame only starts the clock");
        stalls.leave(4.0, Some(6.0));
        assert!(stalls.exit.is_some(), "the end of a frame is what splits the next gap");
        assert_eq!(stalls.paints, 1);
        assert_eq!(stalls.ui_ms, 4.0);
        assert_eq!(stalls.cpu_ms, Some(6.0));
    }

    #[test]
    fn a_size_change_is_counted_between_reports() {
        let mut stalls = Stalls::default();
        stalls.note(false, true, egui::Vec2::new(640.0, 480.0));
        stalls.moved();
        stalls.moved();
        assert_eq!(stalls.moved, 2);
        stalls.note(false, true, egui::Vec2::new(640.0, 480.0));
        assert_eq!(stalls.moved, 0, "a report takes the count with it");
    }

    #[test]
    fn a_gap_between_two_idle_frames_is_not_a_stall() {
        let mut stalls = Stalls::default();
        stalls.note(false, false, egui::Vec2::new(640.0, 480.0));
        stalls.leave(2.0, Some(3.0));
        // Step the clock past the threshold the way a five second pause would.
        stalls.entry = Some(std::time::Instant::now() - std::time::Duration::from_secs(5));
        stalls.note(false, false, egui::Vec2::new(640.0, 480.0));
        assert!(stalls.log.is_none(), "an idle wait is not a stall");
    }

    #[test]
    fn a_gap_inside_the_resize_loop_is_a_stall() {
        let mut stalls = Stalls::default();
        stalls.note(false, true, egui::Vec2::new(640.0, 480.0));
        stalls.leave(2.0, Some(3.0));
        stalls.entry = Some(std::time::Instant::now() - std::time::Duration::from_secs(5));
        let path = std::env::temp_dir().join(format!("just-open-stall-{}.log", std::process::id()));
        stalls.log = Some(path.clone());
        stalls.note(false, true, egui::Vec2::new(640.0, 480.0));
        let written = std::fs::read_to_string(&path).unwrap_or_default();
        let _ = std::fs::remove_file(&path);
        assert!(written.contains("stall"), "a gap inside the loop is what a stall is: {written:?}");
    }
}
