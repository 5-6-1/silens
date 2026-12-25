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

/// The row's runs shaped one at a time, in the order they are drawn, each with the x it starts at.
///
/// Shaping each run from its own *logical* text is what keeps Arabic's joining forms: a run's
/// characters are never reversed in the text handed to the shaper, only its place on the line
/// changes. A right-to-left run is mirrored inside its own box, which reverses the order of its
/// glyphs without re-shaping them.
pub(crate) fn drawn_runs(
    ui: &egui::Ui, text: &str, font: &egui::FontId, colour: egui::Color32, row_height: f32,
    start: f32,
) -> Vec<(f32, std::sync::Arc<egui::Galley>)> {
    let mut out = Vec::new();
    let mut at = start;
    for run in bidi::visual_runs(text) {
        let Some(slice) = text.get(run.range.clone()) else {
            continue;
        };
        let mut job = egui::text::LayoutJob::default();
        job.append(
            slice,
            0.0,
            egui::TextFormat {
                font_id: font.clone(),
                color: colour,
                line_height: Some(row_height),
                ..Default::default()
            },
        );
        job.wrap.max_width = f32::INFINITY;
        let shaped = ui.ctx().fonts_mut(|fonts| fonts.layout_job(job));
        let galley = if run.rtl() {
            let mut mirrored = (*shaped).clone();
            mirrored.mirror_rows();
            std::sync::Arc::new(mirrored)
        } else {
            shaped
        };
        let width = galley.size().x;
        out.push((at, galley));
        at += width;
    }
    out
}

/// A row's characters in the order they are drawn, plus the map back to the logical text.
///
/// The row is shaped once, from `text`; the map says which logical character each drawn one is,
/// which is all the caret, the hit test and the selection band need.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct Visual {
    pub(crate) text: String,
    /// `logical[i]` is the index (in characters) of the logical character drawn at `i`.
    pub(crate) logical: Vec<usize>,
}

/// How far a mixed row has to move to hang off the right edge: zero unless the paragraph's base
/// direction is right to left.
///
/// The runs inside a row are laid out left to right in visual order, so a right-to-left paragraph
/// only needs its *origin* moved — and everything measured on that row (painter, caret, band,
/// click) moves by the same amount, which is why the four ask here instead of each deciding.
pub(crate) fn shift(text: &str, left: f32, right: f32, width: f32) -> f32 {
    match bidi::direction_of(text) {
        bidi::Direction::Rtl => right - width - left,
        _ => 0.0,
    }
}

/// Builds the drawn string of a row, or `None` when the row needs no reordering (its runs all
/// run left to right, the common case).
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn visual(text: &str) -> Option<Visual> {
    let runs = bidi::visual_runs(text);
    if runs.iter().all(|run| !run.rtl()) {
        return None;
    }
    // Byte offset of each character, so a run's byte range can be turned into character indices.
    let mut starts = Vec::with_capacity(text.chars().count() + 1);
    for (at, _) in text.char_indices() {
        starts.push(at);
    }
    starts.push(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut logical = Vec::with_capacity(chars.len());
    for run in runs {
        let from = starts.iter().position(|at| *at == run.range.start).unwrap_or(0);
        let to = starts.iter().position(|at| *at == run.range.end).unwrap_or(chars.len());
        let piece: Vec<usize> = (from..to.min(chars.len())).collect();
        if run.rtl() {
            // Level 1: the run is mirrored; level 2: the numbers inside it are not.
            let mut mirrored: Vec<usize> = piece.iter().rev().copied().collect();
            let mut at = 0;
            while at < mirrored.len() {
                if bidi::in_number(chars[mirrored[at]]) {
                    let begin = at;
                    while at < mirrored.len() && bidi::in_number(chars[mirrored[at]]) {
                        at += 1;
                    }
                    mirrored[begin..at].reverse();
                } else {
                    at += 1;
                }
            }
            for index in mirrored {
                out.push(chars[index]);
                logical.push(index);
            }
        } else {
            for index in piece {
                out.push(chars[index]);
                logical.push(index);
            }
        }
    }
    Some(Visual { text: out, logical })
}

/// Where the character *before* logical `column` is drawn, for a row that needs reordering.
///
/// The result is a visual prefix length, the number the painter measures a galley with; `None`
/// when the row needs no reordering or the column is past its end.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn visual_prefix(text: &str, column: usize) -> Option<usize> {
    let row = visual(text)?;
    if column >= row.logical.len() {
        return Some(row.logical.len());
    }
    let at = row.logical.iter().position(|logical| *logical == column)?;
    Some(at)
}

/// The logical column a visual prefix length lands on: the inverse of `visual_prefix`.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn logical_column(text: &str, prefix: usize) -> Option<usize> {
    let row = visual(text)?;
    Some(row.logical.get(prefix).copied().unwrap_or(row.logical.len()))
}

#[cfg(test)]
mod tests {
    use super::layout;
    use super::shift;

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
    fn a_row_that_runs_left_to_right_is_not_reordered() {
        assert!(super::visual("abc").is_none());
        assert!(super::visual("").is_none());
    }

    #[test]
    fn a_mixed_row_is_drawn_as_one_string_with_a_map_back() {
        let row = super::visual("שלום abc").expect("mixed");
        // The space belongs to the Latin run, so it travels with it.
        assert_eq!(row.text, "abc םולש");
        assert_eq!(row.logical, vec![5, 6, 7, 4, 3, 2, 1, 0]);
    }

    #[test]
    fn the_map_is_a_permutation_of_the_logical_characters() {
        let row = super::visual("שלום abc 12").expect("mixed");
        let mut seen = row.logical.clone();
        seen.sort_unstable();
        assert_eq!(seen, (0..row.logical.len()).collect::<Vec<_>>());
        assert_eq!(row.logical.len(), "שלום abc 12".chars().count());
    }

    #[test]
    fn numbers_inside_a_right_to_left_run_keep_reading_order() {
        let row = super::visual("שלום 123").expect("mixed");
        assert!(row.text.contains("123"), "drawn as {}", row.text);
    }

    #[test]
    fn the_two_maps_are_inverses_of_each_other() {
        let text = "שלום abc";
        for column in 0..text.chars().count() {
            let prefix = super::visual_prefix(text, column).expect("mixed");
            let back = super::logical_column(text, prefix).expect("mixed");
            assert_eq!(back, column, "column {column} came back as {back}");
        }
    }

    #[test]
    fn the_caret_after_the_latin_run_measures_that_run() {
        // The space (logical 4) is drawn third, right after "abc": a caret before it measures 3.
        assert_eq!(super::visual_prefix("שלום abc", 4), Some(3));
        // And the caret at the row's end measures the whole drawn string.
        assert_eq!(super::visual_prefix("שלום abc", 8), Some(8));
    }

    #[test]
    fn a_row_that_needs_no_reordering_has_no_map() {
        assert!(super::visual_prefix("abc", 1).is_none());
        assert!(super::logical_column("abc", 1).is_none());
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

    #[test]
    fn a_right_to_left_paragraph_is_moved_to_the_right_edge() {
        // Runs stay in visual order left to right; only the origin moves, so the whole row ends
        // flush with the right edge instead of starting at the gutter.
        let delta = shift("שלום abc", 10.0, 100.0, 7.0);
        assert_eq!(delta, 83.0);
        // A left-to-right paragraph is not moved at all.
        assert_eq!(shift("abc שלום", 10.0, 100.0, 7.0), 0.0);
        // A row with no strong character counts as left to right.
        assert_eq!(shift("123 456", 10.0, 100.0, 7.0), 0.0);
    }
}
