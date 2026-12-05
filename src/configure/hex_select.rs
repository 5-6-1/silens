//! The geometry of one dump row: where the glyphs sit, and which byte a press means.
//!
//! Kept apart from the drawing so both the bands and the hit test read one arithmetic, and so the
//! renderer stays inside the line budget.

use super::hex::PER_ROW;

/// The width, in characters, of one hex pair and its space.
pub(crate) const HEX_CELLS: f32 = 3.0;
/// The gap that splits a row into two halves of eight, as every dump does.
pub(crate) const HALF_GAP_AT: usize = PER_ROW / 2;

/// The part of a dump row a selection was made in.
///
/// A byte has two spellings on one row — the hex pair and the character — and copying is the one
/// place where the choice matters: a reader who drags across `41 42` wants `41 42`, one who drags
/// across `AB` wants `AB`. The offset column is not a spelling of the byte, it is where it lives,
/// so it never starts a selection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Column {
    #[default]
    Hex,
    Text,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Metrics {
    pub(crate) char_w: f32,
    pub(crate) hex_start: f32,
    pub(crate) ascii_start: f32,
}

impl Metrics {
    pub(crate) fn new(digits: usize, char_w: f32) -> Self {
        let hex_start = (digits as f32 + 2.0) * char_w;
        let hex_width = (PER_ROW as f32 * HEX_CELLS + 1.0) * char_w;
        Self { char_w, ascii_start: hex_start + hex_width + 2.0 * char_w, hex_start }
    }

    /// The left edge of the hex pair for `column`.
    pub(crate) fn hex_cell(&self, column: usize) -> f32 {
        let gap = if column >= HALF_GAP_AT { 1.0 } else { 0.0 };
        self.hex_start + (column as f32 * HEX_CELLS + gap) * self.char_w
    }

    /// The left edge of the character column's cell for `column`.
    pub(crate) fn ascii_cell(&self, column: usize) -> f32 {
        self.ascii_start + column as f32 * self.char_w
    }
}

/// Which byte the pointer is over.
///
/// One row is sixteen bytes; the offset column belongs to no byte, so a press there lands on the
/// first one — an off-by-one would make the band start a byte late, which is the kind of thing a
/// reader notices immediately.
pub(crate) fn byte_at(
    pos: egui::Pos2, origin: egui::Pos2, metrics: &Metrics, row_height: f32, rows: usize, size: u64,
) -> u64 {
    let row =
        (((pos.y - origin.y) / row_height).floor().max(0.0) as usize).min(rows.saturating_sub(1));
    let x = pos.x - origin.x;
    let column = if x >= metrics.ascii_start {
        ((x - metrics.ascii_start) / metrics.char_w).floor().max(0.0) as usize
    } else {
        let mut across = (x - metrics.hex_start).max(0.0);
        if across > HALF_GAP_AT as f32 * HEX_CELLS * metrics.char_w {
            across -= metrics.char_w;
        }
        (across / (HEX_CELLS * metrics.char_w)).floor().max(0.0) as usize
    };
    let byte = row as u64 * PER_ROW as u64 + column.min(PER_ROW - 1) as u64;
    byte.min(size.saturating_sub(1))
}

/// Which column the pointer is over, or `None` in the offset gutter.
///
/// The gutter is left out on purpose: a press there is a press on the row, not on a spelling of a
/// byte, and one press turning the whole row blue reads as "everything got selected".
pub(crate) fn column_at(pos: egui::Pos2, origin: egui::Pos2, metrics: &Metrics) -> Option<Column> {
    let x = pos.x - origin.x;
    if x >= metrics.ascii_start {
        Some(Column::Text)
    } else if x >= metrics.hex_start {
        Some(Column::Hex)
    } else {
        None
    }
}

/// The character column's text for these bytes: what is drawn, so a copy says what was seen.
pub(crate) fn text_of(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| printable(*byte)).collect()
}

/// The clipboard text for these bytes, spelled the way the column they were chosen in spells them.
pub(crate) fn spelled(spelling: Column, bytes: &[u8]) -> String {
    match spelling {
        Column::Hex => bytes.iter().map(|byte| format!("{byte:02x}")).collect::<Vec<_>>().join(" "),
        Column::Text => text_of(bytes),
    }
}

/// How many hex digits the offset column needs, never fewer than eight.
pub(crate) fn offset_digits(size: u64) -> usize {
    let mut digits = 1;
    let mut rest = size.saturating_sub(1);
    while rest >= 16 {
        rest /= 16;
        digits += 1;
    }
    digits.max(8)
}

/// One row split into the hex columns and the printable ones.
///
/// The hex half is padded to a full row so the characters column starts at the same offset on
/// every line — a dump with a ragged right edge is hard to read.
pub(crate) fn row_parts(bytes: &[u8]) -> (String, String) {
    let mut hex = String::with_capacity(PER_ROW * 3);
    let mut text = String::with_capacity(PER_ROW);
    for index in 0..PER_ROW {
        match bytes.get(index) {
            Some(byte) => {
                if index == PER_ROW / 2 {
                    hex.push(' ');
                }
                hex.push_str(&format!("{byte:02x} "));
                text.push(printable(*byte));
            }
            None => {
                if index == PER_ROW / 2 {
                    hex.push(' ');
                }
                hex.push_str("   ");
            }
        }
    }
    while hex.ends_with(' ') {
        hex.pop();
    }
    (hex, text)
}

/// A byte as the character column shows it: the printable ASCII range, and a dot for the rest.
pub(crate) fn printable(byte: u8) -> char {
    match byte {
        0x20..=0x7e => byte as char,
        _ => '.',
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_row_has_sixteen_hex_pairs_and_a_mid_gap() {
        let bytes: Vec<u8> = (0..16).collect();
        let (hex, text) = row_parts(&bytes);
        assert_eq!(hex.split_whitespace().count(), 16);
        assert!(hex.contains("07  08"), "the middle gap falls after the eighth pair: {hex}");
        assert_eq!(text.chars().count(), 16);
    }

    #[test]
    fn the_text_column_says_what_a_person_can_read_and_dots_the_rest() {
        let (_, text) = row_parts(b"AB\x00\xffcd");
        assert_eq!(text, "AB..cd");
    }

    #[test]
    fn a_short_last_row_keeps_the_text_column_at_its_place() {
        let (hex, text) = row_parts(&[0x41]);
        assert_eq!(hex, "41");
        assert_eq!(text, "A");
        // The hex half is padded out to the full width, so column 16 bytes wide lines up.
        assert!(hex.len() < 48);
    }

    #[test]
    fn the_offset_column_is_at_least_eight_digits_wide() {
        assert_eq!(offset_digits(0), 8);
        assert_eq!(offset_digits(255), 8);
        assert_eq!(offset_digits(0x1_0000_0001), 9);
    }

    /// A metric set with a round character width, so the arithmetic in the tests is readable.
    fn metrics() -> Metrics {
        Metrics::new(8, 8.0)
    }

    #[test]
    fn a_hex_cell_steps_three_characters_and_jumps_the_half_gap() {
        let metrics = metrics();
        assert_eq!(metrics.hex_cell(0), metrics.hex_start);
        assert_eq!(metrics.hex_cell(1), metrics.hex_start + 24.0);
        // The eighth pair is pushed one character right by the gap that splits the row.
        assert_eq!(metrics.hex_cell(8), metrics.hex_start + 25.0 * 8.0);
        assert_eq!(metrics.ascii_cell(3), metrics.ascii_start + 24.0);
    }

    #[test]
    fn a_press_lands_on_the_byte_under_it_in_either_column() {
        let metrics = metrics();
        let origin = egui::pos2(100.0, 50.0);
        let height = 18.0;
        // The sixth hex pair of the first row.
        let hex = egui::pos2(origin.x + metrics.hex_start + 5.0 * 24.0 + 2.0, origin.y + 4.0);
        assert_eq!(byte_at(hex, origin, &metrics, height, 4, 64), 5);
        // The fourth character cell of the third row: 2 * 16 + 3.
        let ascii =
            egui::pos2(origin.x + metrics.ascii_start + 3.0 * 8.0 + 1.0, origin.y + 2.5 * height);
        assert_eq!(byte_at(ascii, origin, &metrics, height, 4, 64), 35);
        // The offset column belongs to no byte; a press there takes the first one of the row.
        let gutter = egui::pos2(origin.x + 8.0, origin.y + 1.5 * height);
        assert_eq!(byte_at(gutter, origin, &metrics, height, 4, 64), 16);
    }

    #[test]
    fn a_press_past_the_last_byte_stays_on_it() {
        let metrics = metrics();
        let origin = egui::pos2(0.0, 0.0);
        // Twenty bytes is two rows; a press on the far half of the second row is byte 19, not 31.
        let far = egui::pos2(metrics.ascii_start + 15.0 * 8.0, 9.0 * 18.0);
        assert_eq!(byte_at(far, origin, &metrics, 18.0, 2, 20), 19);
    }

    #[test]
    fn the_column_a_press_was_made_in_is_read_back_from_the_same_metrics() {
        let metrics = metrics();
        let origin = egui::pos2(100.0, 50.0);
        let hex = egui::pos2(origin.x + metrics.hex_start + 2.0, origin.y + 4.0);
        assert_eq!(column_at(hex, origin, &metrics), Some(Column::Hex));
        let text = egui::pos2(origin.x + metrics.ascii_start + 3.0 * 8.0, origin.y + 4.0);
        assert_eq!(column_at(text, origin, &metrics), Some(Column::Text));
        // The offset gutter spells no byte, so it starts no selection.
        let gutter = egui::pos2(origin.x + 8.0, origin.y + 4.0);
        assert_eq!(column_at(gutter, origin, &metrics), None);
    }

    #[test]
    fn a_text_copy_says_what_the_reader_saw_in_the_text_column() {
        assert_eq!(text_of(b"AB\x00\xffcd"), "AB..cd");
        assert_eq!(text_of(&[0x20, 0x7e, 0x7f]), " ~.");
    }

    #[test]
    fn a_copy_spells_the_bytes_the_way_its_column_does() {
        let bytes = b"AB\x00";
        assert_eq!(spelled(Column::Hex, bytes), "41 42 00");
        assert_eq!(spelled(Column::Text, bytes), "AB.");
    }
}
