//! The caret's beat: half a second lit, half dark, solid again the moment a key arrives.
//!
//! The Markdown page has had this for a long time (`configure/markdown/page/page.rs`). The plain page
//! drew a caret that never blinked, so the same window showed two different carets depending on
//! which configuration a file opened in — one blinking, one not (m32564).

use std::cell::Cell;
use std::time::Duration;

/// Half a second lit, half a second dark — the beat Windows itself uses.
pub(crate) const BEAT: f64 = 0.53;

/// Whether the caret is lit `since` seconds after it was last woken, and how long until the next
/// change. A caret dark at the moment a key is pressed makes the reader think the key was lost.
pub(crate) fn blink(since: f64) -> (bool, f64) {
    let phase = since.rem_euclid(BEAT * 2.0);
    if phase < BEAT { (true, BEAT - phase) } else { (false, BEAT * 2.0 - phase) }
}

/// When one tab's caret was last woken, and where it was at the time.
///
/// It lives in the tab, not in a context key: two tabs each have their own caret, and a shared
/// key would make one tab's keystroke wake the other one's caret.
/// The two cells are `Cell`, not plain fields: the caret is drawn through a `&ViewSettings`, and
/// a frame that draws must still be allowed to say when it woke the caret.
#[derive(Default)]
pub(crate) struct Woken {
    at: Cell<usize>,
    time: Cell<Option<f64>>,
}

impl Woken {
    /// The beat for this frame. A new caret offset, or a key this frame, restarts the lit half.
    pub(crate) fn beat(&self, now: f64, at: usize, typed: bool) -> (bool, Duration) {
        match self.time.get() {
            Some(woken) if !typed && self.at.get() == at => {
                let (lit, left) = blink(now - woken);
                (lit, Duration::from_secs_f64(left))
            }
            _ => {
                self.at.set(at);
                self.time.set(Some(now));
                (true, Duration::from_secs_f64(BEAT))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Woken, blink};

    #[test]
    fn a_caret_is_lit_when_it_is_woken_and_dark_half_a_beat_later() {
        assert!(blink(0.0).0, "a caret dark at the moment of a keystroke looks lost");
        assert!(blink(0.4).0);
        assert!(!blink(0.6).0, "the dark half starts after the lit half");
        assert!(blink(1.1).0, "and the next lit half follows it");
    }

    #[test]
    fn the_beat_asks_to_be_looked_at_again_at_the_next_change() {
        assert!((blink(0.2).1 - 0.33).abs() < 0.02);
        assert!((blink(0.8).1 - 0.26).abs() < 0.02);
    }

    #[test]
    fn a_moved_caret_or_a_key_starts_the_lit_half_over() {
        let woken = Woken::default();
        assert!(woken.beat(0.0, 0, false).0, "the first frame is lit");
        assert!(!woken.beat(0.7, 0, false).0, "and it goes dark on its own");
        assert!(woken.beat(0.8, 3, false).0, "a moved caret is lit again");
        assert!(woken.beat(0.85, 3, true).0, "a key brings it back solid");
        assert!(!woken.beat(1.4, 3, false).0, "and the beat resumes from that key");
    }
}
