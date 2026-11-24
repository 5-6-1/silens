//! A heartbeat that says whether a stall is ours or the machine's.
//!
//! A frame gap on its own proves nothing: an idle window has nothing to draw, so the next frame
//! comes whenever the next event does. What matters is a gap while the window is being resized,
//! because then a repaint was wanted and did not happen. And the cause of such a gap is either
//! the UI thread being blocked (our code, or a driver call inside our code) or the whole process
//! being starved — so a second thread keeps ticking, and the log records whether it kept ticking
//! through the gap. It is on by default and writes `%TEMP%\just-open-watch.log`: a window that is
//! open has no console to read, and a stall the reader can feel should leave a record even when it
//! was started by a double click. `JUST_OPEN_WATCH=off` turns it off.

use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// How often the second thread looks.
const TICK: Duration = Duration::from_millis(50);
/// A gap shorter than this is a frame that took its time, not a stall.
const QUIET: u64 = 400;
/// How long after a size change the window is still considered to be moving.
const MOVING: u64 = 2_000;

/// The counters a painter updates and the heartbeat reads.
pub(crate) struct Watch {
    frames: Arc<AtomicU64>,
    moving_until: Arc<AtomicU64>,
    size: Arc<AtomicU64>,
    started: Instant,
}

impl Watch {
    /// Start the heartbeat unless the environment turns it off.
    pub(crate) fn start() -> Self {
        let watch = Watch {
            frames: Arc::new(AtomicU64::new(0)),
            moving_until: Arc::new(AtomicU64::new(0)),
            size: Arc::new(AtomicU64::new(0)),
            started: Instant::now(),
        };
        let Some(path) = chosen_path() else {
            return watch;
        };
        let frames = watch.frames.clone();
        let moving_until = watch.moving_until.clone();
        let started = watch.started;
        std::thread::spawn(move || {
            let now = || started.elapsed().as_millis() as u64;
            let mut seen = frames.load(Ordering::Relaxed);
            let mut quiet = 0;
            let mut reported = 0;
            loop {
                std::thread::sleep(TICK);
                let ticking = frames.load(Ordering::Relaxed);
                if ticking != seen {
                    seen = ticking;
                    quiet = 0;
                    reported = 0;
                    continue;
                }
                if now() > moving_until.load(Ordering::Relaxed) {
                    continue;
                }
                quiet += TICK.as_millis() as u64;
                if quiet >= QUIET && quiet / QUIET > reported {
                    reported = quiet / QUIET;
                    let at = now();
                    let line = format!("{at:>8} ui quiet {quiet}ms heartbeat alive\n");
                    if let Ok(mut file) =
                        std::fs::OpenOptions::new().create(true).append(true).open(&path)
                    {
                        let _ = file.write_all(line.as_bytes());
                    }
                }
            }
        });
        watch
    }

    /// One painted frame, with the window size it was drawn at.
    pub(crate) fn tick(&self, width: f32, height: f32) {
        let size = (width as u64) << 32 | height as u64;
        let previous = self.frames.fetch_add(1, Ordering::Relaxed);
        if previous == 0 || size != self.last_size() {
            self.remember(size);
            let deadline = self.started.elapsed().as_millis() as u64 + MOVING;
            self.moving_until.store(deadline, Ordering::Relaxed);
        }
    }

    fn last_size(&self) -> u64 {
        self.size.load(Ordering::Relaxed)
    }

    fn remember(&self, size: u64) {
        self.size.store(size, Ordering::Relaxed);
    }
}

/// Where the heartbeat writes: `%TEMP%\just-open-watch.log` unless the environment says otherwise.
fn chosen_path() -> Option<PathBuf> {
    match std::env::var_os("JUST_OPEN_WATCH") {
        Some(value) if value == "off" => None,
        Some(value) if value == "on" => Some(default_path()),
        Some(value) => Some(PathBuf::from(value)),
        None => Some(default_path()),
    }
}

fn default_path() -> PathBuf {
    std::env::temp_dir().join("just-open-watch.log")
}
