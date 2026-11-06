//! Input for the unified viewer: the keyboard, the mouse, and the clipboard.

use egui::Rect;

use super::doc::Doc;

/// Where the rows are on screen, so a click can be turned into a caret position.
#[derive(Clone, Copy)]
pub(crate) struct Canvas {
    pub(crate) clip: Rect,
    pub(crate) gutter: f32,
    pub(crate) row_h: f32,
    pub(crate) font_size: f32,
    /// Scroll offset of the view, in pixels.
    pub(crate) offset: f32,
    /// Screen-space top of the viewport.
    pub(crate) screen_top: f32,
    /// First visible row, and the padding above it: with these, a row's y is computed
    /// relative to the viewport instead of from the document's top (f32 loses 8 px a row
    /// at 80 million points).
    pub(crate) first: usize,
    pub(crate) top_pad: f32,
    pub(crate) lines: usize,
}

impl Canvas {
    /// Screen y of a row, through the single geometry function the rows themselves use.
    pub(crate) fn row_y(&self, line: usize) -> f32 {
        super::text_util::row_y(
            self.screen_top,
            self.top_pad,
            self.first,
            line,
            self.row_h,
            self.offset,
        )
    }

    /// Character index under a screen position.
    ///
    /// The column is found by measuring prefixes with the real font, the same way the
    /// row is drawn: an estimate put the click and the glyph ~15% apart on Chinese text.
    pub(crate) fn index_at(&self, ui: &egui::Ui, doc: &Doc, y: f32, x: f32) -> usize {
        // Relative, for the same reason: the absolute product is quantised at huge rows.
        let first_top = self.first as f64 * self.row_h as f64;
        let down = (y - self.screen_top - self.top_pad) as f64 + (self.offset as f64 - first_top);
        let line = self.first + (down / self.row_h as f64).floor().max(0.0) as usize;
        let line = line.min(self.lines.saturating_sub(1));
        let text = doc.line_text(line);
        let font = egui::FontId::monospace(self.font_size);
        let target = x - self.gutter;
        let column = super::viewer_metrics::column_at(ui, &text, &font, target);
        doc.index_of(line, column)
    }
}

/// Click, drag, and double-click. Returns whether the caret or selection changed.
pub(crate) fn pointer(ui: &egui::Ui, doc: &mut Doc, canvas: &Canvas, id: usize) -> Option<i32> {
    let response = ui.interact(
        canvas.clip,
        ui.make_persistent_id(("view-click", id)),
        egui::Sense::click_and_drag(),
    );
    let pointer = ui.input(|input| input.pointer.interact_pos())?;
    let shift = ui.input(|input| input.modifiers.shift);
    // Over text the pointer is an I-beam; that is how a reader knows it can be placed.
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
    }
    if response.double_clicked() {
        let index = canvas.index_at(ui, doc, pointer.y, pointer.x);
        if let Some((from, to)) = doc.word_at(index) {
            doc.move_caret(from, false);
            doc.move_caret(to, true);
        }
        return None;
    }
    if response.clicked() || response.dragged() {
        response.request_focus();
        let index = canvas.index_at(ui, doc, pointer.y, pointer.x);
        doc.move_caret(index, shift || response.dragged());
    }
    // A drag that leaves the view keeps scrolling: the further out, the faster.
    if response.dragged() {
        return scroll_rows(canvas, pointer.y);
    }
    None
}

/// Copy or cut the selection, and paste. Returns whether the text changed.
/// Feed the IME composition to the document and point the candidate window at the
/// caret. Returns whether the text changed.
pub(crate) fn ime(ui: &egui::Ui, doc: &mut Doc, caret_rect: Rect) -> bool {
    let trace = std::env::var_os("JUST_OPEN_IME_LOG").is_some();
    if trace {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        let call = CALLS.fetch_add(1, Ordering::Relaxed) + 1;
        let events = ui.input(|input| {
            input.events.iter().filter(|event| matches!(event, egui::Event::Ime(_))).count()
        });
        eprintln!(
            "[input] ime() call #{call}: {events} events, pass={} completed={}",
            ui.ctx().current_pass_index(),
            ui.ctx().cumulative_pass_nr()
        );
    }
    let mut changed = false;
    for event in ui.input(|input| input.events.clone()) {
        if let egui::Event::Ime(ime) = event {
            match ime {
                // The composition is text in the document, owned by the IME: every event
                // *replaces* that range, so a repeated event cannot double anything.
                egui::ImeEvent::Preedit { text, .. } => {
                    if trace {
                        eprintln!("[input] preedit {text:?}");
                    }
                    doc.ime_preedit(&text);
                    changed = true;
                }
                egui::ImeEvent::Commit(text) => {
                    if trace {
                        eprintln!("[input] commit {text:?}");
                    }
                    doc.ime_commit(&text);
                    changed = true;
                }
                _ => {}
            }
        }
    }
    ui.ctx().output_mut(|output| {
        output.ime = Some(egui::output::IMEOutput {
            purpose: egui::IMEPurpose::Normal,
            rect: caret_rect,
            cursor_rect: caret_rect,
            should_interrupt_composition: false,
        });
    });
    changed
}

pub(crate) fn clipboard(ui: &egui::Ui, doc: &mut Doc) -> bool {
    let mut changed = false;
    let mut copy: Option<String> = None;
    let mut cut = false;
    for event in ui.input(|input| input.events.clone()) {
        match event {
            egui::Event::Copy => copy = doc.selected_text(),
            egui::Event::Cut => {
                copy = doc.selected_text();
                cut = true;
            }
            egui::Event::Paste(text) => {
                doc.insert(&text);
                changed = true;
            }
            _ => {}
        }
    }
    if let Some(text) = copy {
        ui.ctx().copy_text(text);
        if cut {
            doc.backspace();
            changed = true;
        }
    }
    changed
}

/// Apply this frame's keyboard input to the document. Returns whether it changed.
pub(crate) fn keyboard(
    ui: &egui::Ui, doc: &mut Doc, row_h: f32, block_enter: bool, editable: bool,
) -> bool {
    let mut changed = false;
    let (texts, keys, modifiers, page) = ui.input(|input| {
        let texts: Vec<String> = input
            .events
            .iter()
            .filter_map(|event| match event {
                egui::Event::Text(text) => Some(text.clone()),
                _ => None,
            })
            .collect();
        let keys: Vec<egui::Key> = input
            .events
            .iter()
            .filter_map(|event| match event {
                egui::Event::Key { key, pressed: true, .. } => Some(*key),
                _ => None,
            })
            .collect();
        let page = (ui.max_rect().height() / row_h).floor().max(1.0) as usize;
        (texts, keys, input.modifiers, page)
    });

    // One source of truth per character: when this frame's text came from the IME, the
    // platform's plain text event carries the same characters again.
    let ime_owns_text = doc.ime_owns_text();
    for text in texts {
        if modifiers.command || ime_owns_text {
            if std::env::var_os("JUST_OPEN_IME_LOG").is_some() {
                eprintln!("[input] text {text:?} skipped (ime owns this frame)");
            }
            continue;
        }
        if std::env::var_os("JUST_OPEN_IME_LOG").is_some() {
            eprintln!("[input] text {text:?} inserted");
        }

        if editable {
            doc.insert(&text);
            changed = true;
        }
    }

    changed |= clipboard(ui, doc);
    if std::env::var_os("JUST_OPEN_TIMING").is_some() {
        let (line, column) = doc.line_col(doc.caret());
        eprintln!("[viewer] caret={line}:{column} chars={}", doc.text().chars().count());
    }
    let (line, column) = doc.line_col(doc.caret());
    for key in keys {
        if modifiers.command {
            match key {
                egui::Key::A => doc.select_all(),
                egui::Key::Z if modifiers.shift => {
                    changed |= doc.redo();
                }
                egui::Key::Z => {
                    changed |= doc.undo();
                }
                egui::Key::Y => {
                    changed |= doc.redo();
                }
                _ => {}
            }
            continue;
        }
        match key {
            egui::Key::Backspace if editable => {
                doc.backspace();
                changed = true;
            }
            egui::Key::Delete if editable => {
                doc.delete_forward();
                changed = true;
            }
            egui::Key::Enter if !block_enter && editable => {
                doc.insert("\n");
                changed = true;
            }
            egui::Key::Tab if !block_enter && editable => {
                doc.insert("    ");
                changed = true;
            }
            egui::Key::ArrowLeft => {
                let to = doc.prev_char(doc.caret());
                doc.move_caret(to, modifiers.shift);
            }
            egui::Key::ArrowRight => {
                let to = doc.next_char(doc.caret());
                doc.move_caret(to, modifiers.shift);
            }
            egui::Key::ArrowUp => {
                let target = if line == 0 { 0 } else { doc.index_of(line - 1, column) };
                doc.move_caret(target, modifiers.shift);
            }
            egui::Key::ArrowDown => {
                let target = doc.index_of(line + 1, column);
                doc.move_caret(target, modifiers.shift);
            }
            egui::Key::Home => doc.move_caret(doc.index_of(line, 0), modifiers.shift),
            egui::Key::End => {
                let end = doc.line_text(line).chars().count();
                doc.move_caret(doc.index_of(line, end), modifiers.shift);
            }
            egui::Key::PageUp => {
                let target = doc.index_of(line.saturating_sub(page), column);
                doc.move_caret(target, modifiers.shift);
            }
            egui::Key::PageDown => {
                let target = doc.index_of(line + page, column);
                doc.move_caret(target, modifiers.shift);
            }
            _ => {}
        }
    }
    changed
}

/// Rows to scroll for a pointer at `y`, when a drag has left the view.
///
/// The further outside the pointer is, the faster it scrolls — that is what turns a drag
/// past the edge into a usable selection instead of ~1000 rows/second.
pub(crate) fn scroll_rows(canvas: &Canvas, y: f32) -> Option<i32> {
    let overshoot = if y < canvas.clip.top() {
        canvas.clip.top() - y
    } else if y > canvas.clip.bottom() {
        y - canvas.clip.bottom()
    } else {
        return None;
    };
    if overshoot <= 0.0 {
        return None;
    }
    let rows = (overshoot / canvas.row_h).ceil().clamp(1.0, 40.0);
    let direction = if y < canvas.clip.top() { -1 } else { 1 };
    Some(direction * rows as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canvas() -> Canvas {
        Canvas {
            clip: Rect::from_min_max(egui::pos2(0.0, 100.0), egui::pos2(500.0, 600.0)),
            gutter: 30.0,
            row_h: 20.0,
            font_size: 13.0,
            offset: 0.0,
            screen_top: 100.0,
            first: 0,
            top_pad: 0.0,
            lines: 1000,
        }
    }

    #[test]
    fn inside_the_view_asks_for_nothing() {
        assert_eq!(scroll_rows(&canvas(), 300.0), None);
    }

    #[test]
    fn the_further_out_the_faster_it_scrolls() {
        // 10 px past the bottom is one row; 200 px is ten; huge overshoot is capped.
        assert_eq!(scroll_rows(&canvas(), 610.0), Some(1));
        assert_eq!(scroll_rows(&canvas(), 800.0), Some(10));
        assert_eq!(scroll_rows(&canvas(), 99_999.0), Some(40));
        assert_eq!(scroll_rows(&canvas(), -10_000.0), Some(-40));
    }

    #[test]
    fn dragging_above_the_view_scrolls_up() {
        assert_eq!(scroll_rows(&canvas(), 80.0), Some(-1));
        assert_eq!(scroll_rows(&canvas(), 0.0), Some(-5));
    }
    #[test]
    fn a_click_maps_back_to_its_row_far_down_a_huge_file() {
        // The same f32 trap the painter had: at row 4 million, `line * row_h` is quantised.
        let row_h = 19.5;
        let first = 4_145_700usize;
        let mut canvas = canvas();
        canvas.row_h = row_h;
        canvas.first = first;
        canvas.offset = first as f32 * row_h;
        for line in [first, first + 1, first + 17, first + 32] {
            let y = canvas.row_y(line) + 2.0;
            let drawn = canvas.row_h;
            let mapped = (y - canvas.screen_top - canvas.top_pad) as f64
                + (canvas.offset as f64 - first as f64 * drawn as f64);
            let row = canvas.first + (mapped / drawn as f64).floor().max(0.0) as usize;
            assert_eq!(row, line, "row {line} mapped back to {row}");
        }
    }
}
