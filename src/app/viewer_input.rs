//! Input for the unified viewer: the keyboard, the mouse, and the clipboard.

use egui::Rect;

use super::doc::Doc;

thread_local! {
    /// Composition strings committed this frame, so `Event::Text` can skip them.
    static COMMITTED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Record a committed composition for the rest of this frame.
pub(crate) fn note_commit(text: &str) {
    COMMITTED.with(|committed| committed.borrow_mut().push(text.to_owned()));
}

/// Take a committed string if this text event is its duplicate.
fn take_commit(text: &str) -> bool {
    COMMITTED.with(|committed| {
        let mut committed = committed.borrow_mut();
        if let Some(at) = committed.iter().position(|item| item == text) {
            committed.remove(at);
            true
        } else {
            false
        }
    })
}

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
    pub(crate) lines: usize,
}

impl Canvas {
    /// Horizontal advance of one character, matching the drawing code.
    fn advance(&self) -> f32 {
        self.font_size * 0.6
    }

    /// Character index under a screen position.
    pub(crate) fn index_at(&self, doc: &Doc, y: f32, x: f32) -> usize {
        let line = ((y - self.screen_top + self.offset) / self.row_h).floor().max(0.0) as usize;
        let line = line.min(self.lines.saturating_sub(1));
        let column = ((x - self.gutter) / self.advance()).round().max(0.0) as usize;
        let width = doc.line_text(line).chars().count();
        doc.index_of(line, column.min(width))
    }
}

/// Click, drag, and double-click. Returns whether the caret or selection changed.
pub(crate) fn pointer(ui: &egui::Ui, doc: &mut Doc, canvas: &Canvas, id: usize) -> Option<i32> {
    let response = ui.interact(
        canvas.clip,
        ui.make_persistent_id(("view-click", id)),
        egui::Sense::click_and_drag(),
    );
    let Some(pointer) = ui.input(|input| input.pointer.interact_pos()) else {
        return None;
    };
    let shift = ui.input(|input| input.modifiers.shift);
    if response.double_clicked() {
        let index = canvas.index_at(doc, pointer.y, pointer.x);
        if let Some((from, to)) = super::doc_lines::word_at(&doc.text(), index) {
            doc.move_caret(from, false);
            doc.move_caret(to, true);
        }
        return None;
    }
    if response.clicked() || response.dragged() {
        response.request_focus();
        let index = canvas.index_at(doc, pointer.y, pointer.x);
        doc.move_caret(index, shift || response.dragged());
    }
    // A drag that leaves the view keeps scrolling: the further out, the faster.
    if response.dragged() {
        let overshoot = if pointer.y < canvas.clip.top() {
            canvas.clip.top() - pointer.y
        } else if pointer.y > canvas.clip.bottom() {
            pointer.y - canvas.clip.bottom()
        } else {
            0.0
        };
        if overshoot > 0.0 {
            let rows = (overshoot / canvas.row_h).ceil().clamp(1.0, 40.0);
            let direction = if pointer.y < canvas.clip.top() { -1 } else { 1 };
            return Some(direction * rows as i32);
        }
    }
    None
}

/// Copy or cut the selection, and paste. Returns whether the text changed.
/// Feed the IME composition to the document and point the candidate window at the
/// caret. Returns whether the text changed.
pub(crate) fn ime(ui: &egui::Ui, doc: &mut Doc, caret_rect: Rect) -> bool {
    let mut changed = false;
    for event in ui.input(|input| input.events.clone()) {
        if let egui::Event::Ime(ime) = event {
            match ime {
                egui::ImeEvent::Preedit { text, .. } => doc.set_preedit(text),
                egui::ImeEvent::Commit(text) => {
                    // The same characters also arrive as `Event::Text` this frame.
                    crate::app::viewer_input::note_commit(&text);
                    doc.commit(&text);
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
pub(crate) fn keyboard(ui: &egui::Ui, doc: &mut Doc, row_h: f32, caret_rect: Rect) -> bool {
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

    for text in texts {
        if modifiers.command {
            continue;
        }
        // A committed composition arrives twice; the commit already inserted it.
        if take_commit(&text) {
            continue;
        }
        doc.insert(&text);
        changed = true;
    }

    changed |= clipboard(ui, doc);
    if std::env::var_os("JUST_OPEN_TIMING").is_some() {
        let (line, column) = doc.line_col(doc.caret());
        eprintln!("[viewer] caret={line}:{column} chars={}", doc.text().chars().count());
    }
    changed |= ime(ui, doc, caret_rect);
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
            egui::Key::Backspace => {
                doc.backspace();
                changed = true;
            }
            egui::Key::Delete => {
                doc.delete_forward();
                changed = true;
            }
            egui::Key::Enter => {
                doc.insert("\n");
                changed = true;
            }
            egui::Key::Tab => {
                doc.insert("    ");
                changed = true;
            }
            egui::Key::ArrowLeft => doc.move_caret(doc.caret().saturating_sub(1), modifiers.shift),
            egui::Key::ArrowRight => doc.move_caret(doc.caret() + 1, modifiers.shift),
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
