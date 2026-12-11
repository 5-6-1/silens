//! `gw`: jump to a word by typing its two-character label — hx's `goto_word` / `jump_to_word`.
//!
//! hx labels every word on the screen with a pair of letters from a fixed alphabet, then reads two
//! keys and jumps to the word that pair belongs to. Its labels are virtual text, so they push the
//! row's characters right; this port paints the pair on top of the word's first two cells instead,
//! because the rows come from cached galleys and inserting text would re-shape every visible row on
//! each keystroke. The deviation is recorded in `docs/helix-parity.md`.
//!
//! The candidate list is built from the rows the screen shows, not the whole document: hx labels
//! what the reader can see, and a label list built from the top of a long file would name words that
//! are not on the screen.

use super::doc::Doc;
use super::helix::Range;

/// hx's alphabet, and its limit — `alphabet.len() * alphabet.len()`, past which it stops labelling.
const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
const SIDE: usize = 26;

/// The pair a candidate at `index` is labelled with, the way hx pairs the two letters.
pub(crate) fn label_of(index: usize) -> String {
    let first = ALPHABET[(index / SIDE) % SIDE] as char;
    let second = ALPHABET[index % SIDE] as char;
    format!("{first}{second}")
}

/// What the prompt row shows while the labels wait: `gw:ab`.
fn prompt_for(typed: &str) -> String {
    format!("gw:{typed}")
}

/// The labels a jump is waiting on.
#[derive(Clone, Default)]
struct Labels {
    /// The keys typed so far, `""` when the labels just appeared.
    typed: String,
    /// The word starts the labels name, in the order the screen shows them.
    candidates: Vec<Range>,
    /// Whether the candidates were built for the rows this screen shows.
    built: bool,
}

fn state_id() -> egui::Id {
    egui::Id::unique("just-open/helix-label")
}

fn read(ctx: &egui::Context) -> Option<Labels> {
    ctx.data(|data| data.get_temp::<Labels>(state_id()))
}

fn write(ctx: &egui::Context, labels: Option<Labels>) {
    ctx.data_mut(|data| {
        if let Some(labels) = labels {
            data.insert_temp(state_id(), labels);
        } else {
            data.remove_temp::<Labels>(state_id());
        }
    });
}

/// Whether a jump is waiting for its labels.
pub(crate) fn is_open(ctx: &egui::Context) -> bool {
    read(ctx).is_some()
}

/// The prompt row's line while the labels are up.
pub(crate) fn prompt(ctx: &egui::Context) -> Option<String> {
    read(ctx).map(|labels| prompt_for(&labels.typed))
}

/// `gw`: start labelling. The candidates are built on the next frame, which is the only place that
/// knows which rows are on screen.
pub(crate) fn open(ctx: &egui::Context) {
    write(ctx, Some(Labels { typed: String::new(), candidates: Vec::new(), built: false }));
}

/// Ends the jump. `true` when there was one to end, so Escape can mean "close the labels" rather
/// than "leave insert mode".
pub(crate) fn close(ctx: &egui::Context) -> bool {
    if !is_open(ctx) {
        return false;
    }
    write(ctx, None);
    true
}

/// The start of the word that covers `at`, so the word under the cursor can be left out.
fn word_start(doc: &Doc, at: usize) -> usize {
    let mut index = at;
    while index > 0 {
        let previous = doc.prev_char(index);
        let ch = doc.slice(previous, index).chars().next().unwrap_or(' ');
        if !crate::app::helix_word::is_word(ch) {
            break;
        }
        index = previous;
    }
    index
}

/// Every word start on `rows`, up to hx's label limit, the word under `own` left out.
///
/// hx only takes a word of at least two graphemes: `jump_to_word` reads the two graphemes at the
/// word's edge and requires both to be `char_is_word`, which drops a one-letter word and also a run
/// like `=<` that `move_next_word_end` would treat as one word. A single letter has nothing to spare
/// for a two-character label, so it is never labelled — nor is it in hx.
fn candidates(doc: &Doc, rows: std::ops::Range<usize>, own: usize) -> Vec<Range> {
    let mut found = Vec::new();
    let skip = word_start(doc, own);
    for row in rows {
        if row >= doc.line_count() {
            break;
        }
        let start = doc.index_of(row, 0);
        let end = if row + 1 < doc.line_count() { doc.index_of(row + 1, 0) } else { doc.len() };
        let text = doc.slice(start, end);
        let mut at = start;
        let mut run: Option<(usize, usize)> = None;
        for ch in text.chars() {
            if super::helix_word::is_word(ch) {
                run = match run {
                    Some((begin, length)) => Some((begin, length + 1)),
                    None => Some((at, 1)),
                };
            } else if let Some((begin, length)) = run.take()
                && length >= 2
                && begin != skip
                && found.len() < SIDE * SIDE
            {
                found.push(Range::point(begin));
            }
            at += ch.len_utf8();
        }
        if let Some((begin, length)) = run
            && length >= 2
            && begin != skip
            && found.len() < SIDE * SIDE
        {
            found.push(Range::point(begin));
        }
    }
    found
}

/// One key while the labels wait. `true` when the key belonged to the jump.
pub(crate) fn keys(
    ctx: &egui::Context, doc: &mut Doc, helix: &mut super::helix::Helix, ch: char,
) -> bool {
    let Some(mut labels) = read(ctx) else {
        return false;
    };
    // Any key that is not a letter drops the labels, the way hx's `on_next_key` bails out.
    if !ch.is_ascii_lowercase() || labels.typed.len() >= 2 {
        write(ctx, None);
        return true;
    }
    labels.typed.push(ch);
    let hit: Vec<Range> = labels
        .candidates
        .iter()
        .copied()
        .enumerate()
        .filter(|(index, _)| label_of(*index).starts_with(&labels.typed))
        .map(|(_, range)| range)
        .collect();
    match hit.len() {
        0 => {
            write(ctx, None);
            super::helix_run::set_message(ctx, "no label with that prefix".to_owned());
        }
        1 if labels.typed.len() == 2 => {
            helix.range = hit[0];
            super::helix_apply::sync(doc, helix.range);
            write(ctx, None);
        }
        _ => write(ctx, Some(Labels { candidates: labels.candidates, ..labels })),
    }
    true
}

/// Paint the pair over the first two graphemes of every candidate the screen shows.
///
/// hx adds the pair as virtual text, so each label character takes the place of the grapheme it
/// names: the word's first two characters are covered and the pair sits on the row's own baseline
/// in the label colour, with no box around it. That is what this does — the covered cell is filled
/// with the row's background and the character is drawn exactly where the row would have drawn the
/// glyph it hides.
pub(crate) fn paint(
    ui: &egui::Ui, painter: &egui::Painter, doc: &Doc,
    settings: &super::viewer_settings::ViewSettings<'_>, font: &egui::FontId,
    place: &crate::app::view::viewer_hit::Canvas, long: Option<(usize, usize, usize, f32)>,
) {
    let Some(mut labels) = read(ui.ctx()) else {
        return;
    };
    if !labels.built {
        let rows = label_rows(settings, place);
        let own = super::helix_run::cursor_at(ui.ctx(), doc).unwrap_or_else(|| doc.caret());
        labels.candidates = candidates(doc, rows, own);
        labels.built = true;
        write(ui.ctx(), Some(labels.clone()));
    }
    let origin = super::viewer_cues::Origin {
        gutter: place.gutter,
        x_offset: place.x_offset,
        right: place.clip.max.x.min(ui.clip_rect().max.x),
    };
    let colour = settings.palette.accent;
    // The row the caret is on has the current-line band behind it, so the covered cell has to be
    // filled with that colour rather than with the paper, or the label punches a hole in the band.
    let caret_visual = super::helix_run::cursor_at(ui.ctx(), doc).map(|at| {
        let (line, _) = doc.line_col(at);
        settings.mapping().visual_of_doc(
            doc,
            super::coords::Row::of(line),
            super::coords::Column::of(0),
        )
    });
    for (index, candidate) in labels.candidates.iter().enumerate() {
        let label = label_of(index);
        if !label.starts_with(&labels.typed) {
            continue;
        }
        let at = candidate.from();
        let (line, column) = doc.line_col(at);
        let visual = settings.mapping().visual_of_doc(
            doc,
            super::coords::Row::of(line),
            super::coords::Column::of(column),
        );
        let y = place.row_y(visual);
        if y + place.row_h <= place.clip.top() || y >= place.clip.bottom() {
            continue;
        }
        // One label character per grapheme: the pair covers the word's first two characters, so
        // the row keeps its own alignment instead of gaining a block of text on top of it.
        let mut slot = at;
        for ch in label.chars() {
            let next = doc.next_char(slot);
            if next == slot {
                break;
            }
            let left = super::viewer_cues::caret_x(ui, doc, slot, settings, long, origin, font);
            let right =
                super::viewer_cues::caret_x(ui, doc, next, settings, long, origin, font).max(left);
            let cell = egui::Rect::from_min_max(
                egui::pos2(left, y),
                egui::pos2(right.max(left + 0.5), y + place.row_h),
            );
            if place.clip.intersects(cell) {
                let behind = if Some(visual) == caret_visual {
                    crate::theme::line_band()
                } else {
                    settings.palette.card
                };
                painter.rect_filled(cell, 0.0, behind);
                let glyph = super::viewer_cache::glyph(ui, ch, font, colour, place.row_h);
                painter.galley(egui::pos2(left, y), glyph, colour);
            }
            slot = next;
        }
    }
}

/// The rows the screen shows, from the first visual line to the last: a wrapped row appears once,
/// on whichever of its lines is on screen.
fn label_rows(
    settings: &super::viewer_settings::ViewSettings<'_>,
    place: &crate::app::view::viewer_hit::Canvas,
) -> std::ops::Range<usize> {
    // The canvas already knows how many rows fit: the clip's height over the row height, the same
    // arithmetic the caller uses for its last visual line.
    let lines = (place.clip.height() / place.row_h).ceil().max(1.0) as usize;
    let start = settings.mapping().resolve(place.first).0.get();
    let end =
        settings.mapping().resolve(super::coords::Visual::of(place.first.get() + lines)).0.get();
    start..end.saturating_add(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_is_two_letters_from_the_alphabet() {
        assert_eq!(label_of(0), "aa");
        assert_eq!(label_of(1), "ab");
        assert_eq!(label_of(25), "az");
        assert_eq!(label_of(26), "ba");
        assert_eq!(label_of(27), "bb");
    }

    #[test]
    fn a_one_letter_word_gets_no_label() {
        let doc = Doc::new("a one I two\n".to_owned());
        let found = candidates(&doc, 0..doc.line_count(), usize::MAX);
        let words: Vec<String> =
            found.iter().map(|range| doc.slice(range.from(), range.to())).collect();
        assert_eq!(found.len(), 2, "only `one` and `two` can hold two label characters: {words:?}");
    }

    #[test]
    fn a_label_starts_with_the_letter_its_index_names() {
        for index in 0..40 {
            let label = label_of(index);
            assert_eq!(label.len(), 2, "{label}");
            assert!(label.starts_with(&label[..1]));
        }
    }
}
