//! Frame timing, on demand.
//!
//! "Scrolling feels smooth" is a claim about milliseconds, and the only honest way to answer it is
//! to measure the frames. Set `JUST_OPEN_FRAMES=<path>` and every windowful of frames appends one
//! line to that file: how many frames, and the median / p95 / worst of them. Off by default, and
//! off costs one `Option` check per frame.

use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

/// Frames per summary: at 60 Hz that is about two seconds of reading.
const WINDOW: usize = 120;

/// A frame this slow is jank the reader can see, so it is written alone and at once — a jump to
/// line 600000 would otherwise hide inside a two-second average.
const SLOW: f32 = 20.0;

/// The frame clock, when it is running.
#[derive(Default)]
pub(crate) struct Frames {
    started: Option<Instant>,
    samples: Vec<f32>,
    path: Option<PathBuf>,
}

impl Frames {
    /// Start timing when the environment asks for it.
    pub(crate) fn new() -> Self {
        Self { path: std::env::var_os("JUST_OPEN_FRAMES").map(PathBuf::from), ..Self::default() }
    }

    pub(crate) fn begin(&mut self) {
        if self.path.is_some() {
            self.started = Some(Instant::now());
        }
    }

    /// Close the frame; every [`WINDOW`] frames, write the summary.
    pub(crate) fn end(&mut self) {
        let Some(started) = self.started.take() else {
            return;
        };
        let millis = started.elapsed().as_secs_f32() * 1000.0;
        self.samples.push(millis);
        if millis >= SLOW
            && let Some(path) = &self.path
        {
            self.append(path, &format!("slow {millis:.1}"));
        }
        if self.samples.len() < WINDOW {
            return;
        }
        if let Some(path) = &self.path {
            self.append(path, &summary(&self.samples));
        }
        self.samples.clear();
    }

    fn append(&self, path: &std::path::Path, line: &str) {
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(file, "{line}");
        }
    }
}

/// `frames 120 p50 1.2 p95 3.4 max 9.9` — one line, greppable, milliseconds.
pub(crate) fn summary(samples: &[f32]) -> String {
    let mut sorted = samples.to_vec();
    sorted.sort_by(f32::total_cmp);
    let at = |fraction: f32| {
        let index = ((sorted.len().saturating_sub(1)) as f32 * fraction) as usize;
        sorted[index.min(sorted.len().saturating_sub(1))]
    };
    let worst = sorted.last().copied().unwrap_or_default();
    format!("frames {} p50 {:.1} p95 {:.1} max {:.1}", sorted.len(), at(0.50), at(0.95), worst)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_summary_names_the_median_the_high_end_and_the_worst() {
        let samples: Vec<f32> = (1..=100).map(|n| n as f32).collect();
        let line = super::summary(&samples);
        assert_eq!(line, "frames 100 p50 50.0 p95 95.0 max 100.0");
    }

    #[test]
    fn one_frame_is_its_own_summary() {
        assert_eq!(super::summary(&[4.25]), "frames 1 p50 4.2 p95 4.2 max 4.2");
    }
}
