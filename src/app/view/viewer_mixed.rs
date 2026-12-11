//! Where each run of a mixed-direction row goes: the left-to-right layout a painter needs.
//!
//! A row whose text is all one direction is `viewer_rtl`'s job. This is the other case: a Latin
//! word inside a Hebrew sentence, a number inside Arabic. UAX #9 gives the runs in the order they
//! are drawn; this places them and hands each one its own direction, so the painter can mirror
//! only the right-to-left runs and leave the Latin ones as they are.

use crate::text::bidi;

/// One run placed on the row.
///
/// Not wired into the painter yet: P1.5b's drawing side adopts it, and the tests pin the order it
/// will hand over.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct Placed {
    /// The run's byte range in the *logical* text, so the painter shapes its own substring.
    pub(crate) range: std::ops::Range<usize>,
    /// Drawn mirrored, hanging off its own right side.
    pub(crate) rtl: bool,
    /// Distance from the row's left edge to this run.
    pub(crate) start: f32,
    pub(crate) width: f32,
}

/// Lays a row's runs out in visual order, measuring each with `measure`.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn layout(text: &str, mut measure: impl FnMut(&str) -> f32) -> Vec<Placed> {
    let mut out = Vec::new();
    let mut x = 0.0;
    for run in bidi::visual_runs(text) {
        let Some(slice) = text.get(run.range.clone()) else {
            continue;
        };
        let width = measure(slice);
        out.push(Placed { range: run.range.clone(), rtl: run.rtl(), start: x, width });
        x += width;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::layout;

    /// One point per character: the tests care about order and position, not about pixels.
    fn wide(text: &str) -> f32 {
        text.chars().count() as f32
    }

    #[test]
    fn a_left_to_right_row_is_one_run_from_zero() {
        let placed = layout("abc", wide);
        assert_eq!(placed.len(), 1);
        assert_eq!((placed[0].start, placed[0].width, placed[0].rtl), (0.0, 3.0, false));
    }

    #[test]
    fn a_latin_word_in_a_hebrew_row_comes_first() {
        // Right-to-left paragraph: the algorithm puts the Latin run on the left.
        let text = "שלום abc";
        let placed = layout(text, wide);
        assert_eq!(placed.len(), 2);
        assert!(!placed[0].rtl, "the latin run is drawn first");
        assert!(placed[1].rtl);
        assert!(text.get(placed[0].range.clone()).unwrap().contains("abc"));
        assert_eq!(placed[1].start, placed[0].width);
    }

    #[test]
    fn a_hebrew_word_in_a_latin_row_stays_after_it() {
        let text = "abc שלום";
        let placed = layout(text, wide);
        assert_eq!(placed.len(), 2);
        assert!(!placed[0].rtl);
        assert!(placed[1].rtl);
        assert_eq!(placed[0].start, 0.0);
    }

    #[test]
    fn the_runs_cover_the_row_without_a_gap() {
        let placed = layout("abc שלום 123", wide);
        let mut edge = 0.0;
        for run in &placed {
            assert!((run.start - edge).abs() < 0.001, "gap before {:?}", run.range);
            edge = run.start + run.width;
        }
        assert_eq!(edge, wide("abc שלום 123"));
    }
}
