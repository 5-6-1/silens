//! Hex view: any file's bytes as offsets, hex, and the printable ones as characters.
//!
//! This is the door that was missing. A binary page said "its bytes are not text" and offered
//! nothing to press; the only advice was to hunt through a menu for a configuration that might
//! render it. Bytes always have one honest presentation, so the door is here: choose this
//! configuration for any file and look at what is actually there.
//!
//! Only the visible rows are read: one `read_range` per visible row per frame, each opening,
//! seeking and reading that row, instead of allocating the whole file. A zip member (an indirect
//! source) reads through the same call.

use egui::{RichText, Ui};

use super::hex_select::{Column, Metrics, byte_at, column_at, offset_digits, row_parts, spelled};
use super::{Identity, Parameter, Render, RenderConfigure, View};
use crate::i18n::{self, Val};
use silens::types::document::Document;

/// Bytes on one row. Sixteen is what every hex dump uses: it fits a 100-column line and keeps
/// the offset column proportional to the width of the data.
pub(crate) const PER_ROW: usize = 16;

/// Room kept to the right of a dump row for the scroll rail and its grab strip.
///
/// The rail lives inside the column's right edge; without this gutter its track is painted over
/// the last characters of the ASCII column and clips them under the pointer. Twenty points hold
/// the full 12-point track plus the 18-point grab strip on a margin of its own.
const RAIL_GUTTER: f32 = 20.0;

/// Where each part of a row starts, measured from the row's left edge.
///
/// One function for both the painter and the hit test: a band that disagrees with the glyphs by a
/// pixel is worse than no band at all, and two copies of this arithmetic is how that happens.
#[derive(Default)]
pub struct HexRender {
    /// Where the drag started; `None` until the reader selects a byte.
    anchor: Option<u64>,
    /// The byte the pointer last landed on.
    focus: Option<u64>,
    /// The column the drag started in: it decides whether a copy says `41 42` or `AB`.
    spelling: Column,
    /// The offset a drag on this view's rail asked for.
    rail: super::scroll_rail::Pending,
}

impl HexRender {
    /// The selected bytes, as a byte range. A click is a one-byte selection.
    fn selected(&self) -> Option<(u64, u64)> {
        let anchor = self.anchor?;
        let focus = self.focus?;
        Some((anchor.min(focus), anchor.max(focus)))
    }
}

impl Render for HexRender {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        // A dump row is a drawing, not a run of text. Left to egui, one drag selects the offset,
        // the hex and the characters as three labels of one text selection — the wrong unit, and
        // the reason a press anywhere painted the whole row. A byte is the unit here.
        ui.style_mut().interaction.selectable_labels = false;
        let source = view.doc.source().clone();
        let size = view.doc.size();
        if size == 0 {
            ui.label(RichText::new(i18n::t("hex-empty")).size(13.0).color(view.palette.text2));
            return;
        }
        let digits = offset_digits(size);
        // The reader's size from the configuration panel; the dump is monospaced text like any
        // other, so it obeys the same knob.
        let size_pt = view.params.number("size").unwrap_or(super::typography::SIZE_DEFAULT);
        let font = egui::FontId::monospace(size_pt);
        // A row is a line of that font plus a little air.
        let row_height = size_pt * 1.35;
        let rows = size.div_ceil(PER_ROW as u64) as usize;
        // The palette, read before the closure borrows the view.
        let ink = view.palette.text;
        let faint = view.palette.text3;
        let gutter = view.palette.accent_soft;
        let band = view.palette.selection;
        // Every glyph of a dump is the same width, so one measurement lays out a row and answers
        // the hit test alike.
        // Measured by laying four glyphs out rather than asking the font: the painter's own answer
        // is the one that will place the text, so the bands cannot drift from it.
        let char_w = (ui
            .painter()
            .layout_no_wrap("0000".to_owned(), font.clone(), egui::Color32::WHITE)
            .size()
            .x
            / 4.0)
            .max(1.0);
        let metrics = Metrics::new(digits, char_w);
        // A dump is a block of fixed-width text: it sits in the middle of the window at the width
        // of one full row, rather than hugging the top-left corner of a wide screen.
        let sample = format!("{:0digits$}  {} {}", "0", "aa ".repeat(PER_ROW), ".".repeat(PER_ROW));
        let wanted =
            ui.painter().layout_no_wrap(sample, font.clone(), egui::Color32::WHITE).size().x;
        let mut next = 0.0;
        // The block is the dump plus its rail gutter. When the window is too narrow for the full
        // row the trailing gutter stays at the viewport's right, so scrolling to the far end still
        // leaves every glyph left of the rail rather than underneath it.
        let content = wanted + RAIL_GUTTER;
        super::centred::column(ui, content, super::centred::AIR, |ui| {
            let mut area = super::scroll_rail::area(
                egui::ScrollArea::both().id_salt("hex-view"),
                &mut self.rail,
            );
            if view.scroll_pending {
                area = area.vertical_scroll_offset(view.scroll_offset);
            }
            let scroll = area.auto_shrink([false, false]).show(ui, |ui| {
                let (rect, response) = ui.allocate_exact_size(
                    egui::vec2(content, rows as f32 * row_height),
                    egui::Sense::click_and_drag(),
                );
                let origin = rect.min;
                // A press sets the anchor, a drag moves the far end, a click selects that one byte.
                if let Some(pos) = response.interact_pointer_pos() {
                    let byte = byte_at(pos, origin, &metrics, row_height, rows, size);
                    if response.drag_started() || response.clicked() {
                        // The offset column is where a byte lives, not a spelling of it: a press
                        // there starts nothing, so one click cannot paint the whole row.
                        if let Some(column) = column_at(pos, origin, &metrics) {
                            self.anchor = Some(byte);
                            self.focus = Some(byte);
                            self.spelling = column;
                        }
                    } else if response.dragged() {
                        self.focus = Some(byte);
                    }
                }
                let selected = self.selected();
                // A selection is only worth making if it can leave the window: `C-c` copies the
                // chosen bytes the way the column it was dragged in spells them.
                if let Some((from, to)) = selected {
                    let asked = {
                        let facts = crate::configure::input_facts::InputFacts::capture(ui.ctx());
                        facts.modifiers().command && facts.pressed(egui::Key::C)
                    };
                    if asked {
                        let len = ((to - from + 1).min(1 << 20)) as usize;
                        if let Ok(bytes) = source.read_range(from, len) {
                            ui.ctx().copy_text(spelled(self.spelling, &bytes));
                        }
                        let facts = crate::configure::input_facts::InputFacts::capture(ui.ctx());
                        facts.retain(|event| {
                            !matches!(
                                event,
                                crate::configure::input::InputEvent::Key {
                                    key: crate::configure::input::Key::C,
                                    pressed: true,
                                    modifiers,
                                    ..
                                } if modifiers
                                    .matches_logically(crate::configure::input::Modifiers::COMMAND)
                            )
                        });
                    }
                }
                let clip = ui.clip_rect();
                let painter = ui.painter();
                let first =
                    (((clip.top() - origin.y) / row_height).floor().max(0.0) as usize).min(rows);
                let last =
                    (((clip.bottom() - origin.y) / row_height).ceil().max(0.0) as usize).min(rows);
                for row in first..last {
                    let y = origin.y + row as f32 * row_height;
                    let start = row as u64 * PER_ROW as u64;
                    let len = (size - start).min(PER_ROW as u64) as usize;
                    let bytes = match source.read_range(start, len) {
                        Ok(bytes) => bytes,
                        Err(error) => {
                            painter.text(
                                egui::pos2(origin.x, y),
                                egui::Align2::LEFT_TOP,
                                i18n::tf(
                                    "hex-unreadable",
                                    &[("error", Val::Str(error.to_string()))],
                                ),
                                font.clone(),
                                faint,
                            );
                            continue;
                        }
                    };
                    // The bands sit under the glyphs: the hex pair and its character, never the
                    // offset column, so a reader can see which bytes are chosen.
                    if let Some((from, to)) = selected {
                        for index in 0..bytes.len() {
                            let byte = start + index as u64;
                            if byte < from || byte > to {
                                continue;
                            }
                            let hex_cell = egui::Rect::from_min_size(
                                egui::pos2(origin.x + metrics.hex_cell(index), y),
                                egui::vec2(2.0 * char_w, row_height),
                            );
                            painter.rect_filled(hex_cell, 2.0, band);
                            let char_cell = egui::Rect::from_min_size(
                                egui::pos2(origin.x + metrics.ascii_cell(index), y),
                                egui::vec2(char_w, row_height),
                            );
                            painter.rect_filled(char_cell, 2.0, band);
                        }
                    }
                    let (head, tail) = row_parts(&bytes);
                    painter.text(
                        egui::pos2(origin.x, y),
                        egui::Align2::LEFT_TOP,
                        format!("{start:0digits$x}"),
                        font.clone(),
                        gutter,
                    );
                    painter.text(
                        egui::pos2(origin.x + metrics.hex_start, y),
                        egui::Align2::LEFT_TOP,
                        head,
                        font.clone(),
                        ink,
                    );
                    painter.text(
                        egui::pos2(origin.x + metrics.ascii_start, y),
                        egui::Align2::LEFT_TOP,
                        tail,
                        font.clone(),
                        faint,
                    );
                }
            });
            super::scroll_rail::show(
                ui,
                ui.clip_rect(),
                scroll.state.clamped_offset().y,
                scroll.content_size.y,
                &mut self.rail,
            );
            next = scroll.state.clamped_offset().y;
        });
        view.scroll_offset = next;
        view.reached_end = true;
    }
}

impl Identity for HexConfigure {
    fn name(&self) -> &'static str {
        "十六进制"
    }

    /// No suffix: every file can be looked at this way, and a `.txt` with a broken encoding
    /// needs it as much as an `.exe`.
    fn suit(&self) -> &'static [&'static str] {
        &[]
    }
}

/// The hex configuration itself.
#[derive(Clone, Copy, Debug, Default)]
pub struct HexConfigure;

impl crate::configure::Configure for HexConfigure {}
impl RenderConfigure for HexConfigure {
    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(HexRender::default()))
    }

    /// The renderer wants the bytes, not a decoding of them.
    fn loads_text(&self) -> bool {
        false
    }

    fn renders_binary(&self) -> bool {
        true
    }

    fn any_suffix(&self) -> bool {
        true
    }

    /// The same knobs as any text configuration: the dump is text, and a reader who needs
    /// 18 points for a hex view needs it here too. Wrap is meaningless (rows are fixed at
    /// sixteen bytes) but harmless: the panel's invariant is one size, one family, one flag.
    fn parameters(&self) -> Vec<Parameter> {
        super::typography_parameters()
    }
}

/// The configuration's index in the registry, for the binary page's "look at the bytes" button.
pub(crate) fn index() -> Option<usize> {
    super::CONFIGURES.iter().position(|configure| configure.name() == HexConfigure.name())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hex_configuration_takes_any_suffix_and_needs_no_text() {
        assert!(HexConfigure.admits(Some("exe")) || HexConfigure.any_suffix());
        assert!(HexConfigure.renders_binary());
        assert!(!HexConfigure.loads_text());
    }
}
