//! The keyboard, the clipboard, and the IME: everything that types into a document.

use crate::app::doc::Doc;
// The canvas is the geometry a click resolves against; it lives in `viewer_hit`.
pub(crate) use crate::app::view::viewer_hit::Canvas;

/// Where the rows are on screen, so a click can be turned into a caret position.
///
/// Click, drag, and double-click, plus the right-click menu. The first answer is how many rows
/// to scroll for a drag that left the view; the second is the menu item the reader picked.
pub(crate) fn pointer(
    ui: &egui::Ui, doc: &mut Doc, canvas: &Canvas, map: crate::app::find::mapping::Mapping<'_>,
    id: usize,
) -> (Option<i32>, Option<crate::Action>) {
    let response = ui.interact(
        canvas.clip,
        ui.make_persistent_id(("view-click", id)),
        egui::Sense::click_and_drag(),
    );
    // Tab belongs to the text, not to egui's walk between widgets, and egui decides to move focus
    // before any application code runs. The filter must be re-set every frame, while we hold focus.
    ui.memory_mut(|memory| {
        memory.set_focus_lock_filter(
            response.id,
            egui::EventFilter { tab: true, ..Default::default() },
        );
    });
    // The menu hangs off the widget that owns the text: a second one over the same rectangle would
    // take the primary clicks away and the caret would stop moving.
    let menu = crate::app::ui::context_menu::attach(&response);
    // Only the primary button drags text: `is_pointer_button_down_on` is true for any button.
    let down =
        response.is_pointer_button_down_on() && ui.input(|input| input.pointer.primary_down());
    // Over text the pointer is an I-beam; the gutter is not text, and a drag keeps it while held.
    let drag_id = egui::Id::unique("just-open/text-drag");
    let held = ui.ctx().data(|data| data.get_temp::<bool>(drag_id).unwrap_or(false));
    let pointer = ui.input(|input| input.pointer.interact_pos().or(input.pointer.latest_pos()));
    // Geometry, not hover bookkeeping: `contains_pointer` blinks false for a frame after release.
    let over_the_text = pointer.is_some_and(|at| canvas.clip.contains(at) && at.x >= canvas.gutter);
    let pressed = ui.input(|input| input.pointer.primary_pressed());
    let dragging = down && (held || (pressed && over_the_text));
    ui.ctx().data_mut(|data| data.insert_temp(drag_id, dragging));
    if shows_text_cursor(over_the_text, dragging, pointer.is_some_and(|at| at.x < canvas.gutter)) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
    }
    let Some(pointer) = pointer else { return (None, menu) };
    let shift = ui.input(|input| input.modifiers.shift);
    if pointer.x < canvas.gutter {
        return (None, menu);
    }
    if response.double_clicked() {
        let index = canvas.index_at(ui, doc, map, pointer.y, pointer.x);
        if let Some((from, to)) = doc.word_at(index) {
            doc.move_caret(from, false);
            doc.move_caret(to, true);
        }
        return (None, menu);
    }
    // A right click picks the place it happened, so the menu acts on the word under the pointer.
    if response.secondary_clicked() {
        let index = canvas.index_at(ui, doc, map, pointer.y, pointer.x);
        // Right-clicking inside a selection keeps it: the menu's copy and cut are about that text.
        let inside = doc.selection().is_some_and(|(from, to)| from <= index && index <= to);
        if !inside {
            doc.move_caret(index, false);
        }
        // The click did all the placing it was going to do. Falling through to the extend branch
        // below made every right click select from the old caret to the pointer.
        return (None, menu);
    }
    let pressed_now = ui.input(|input| input.pointer.primary_pressed());
    if let Some(step) = pointer_move(shift, pressed_now && response.contains_pointer(), down) {
        response.request_focus();
        let index = canvas.index_at(ui, doc, map, pointer.y, pointer.x);
        doc.move_caret(index, matches!(step, PointerMove::Extend));
    }
    // A drag that leaves the view keeps scrolling: the further out, the faster.
    if response.dragged() {
        return (crate::app::view::viewer_hit::scroll_rows(canvas, pointer.y), menu);
    }
    (None, menu)
}

// The IME path lives in `viewer_ime`, beside the document hooks it calls.

/// Whether the pointer over the text surface should look like a text cursor.
///
/// A held button counts as being over the text: egui stops calling a widget hovered while a drag
/// is in flight, so checking the hover alone made the cursor flip back to the arrow between
/// frames while a selection was being dragged.
fn shows_text_cursor(over_the_text: bool, held: bool, in_gutter: bool) -> bool {
    (over_the_text || held) && !in_gutter
}

/// Whether a selection is being dragged right now: the frame then keeps the I-beam even on passes
/// that never reach the body (each pass has its own platform output, so a skipped body blinked).
pub(crate) fn dragging_text(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp::<bool>(egui::Id::unique("just-open/text-drag")).unwrap_or(false))
}
pub(crate) use crate::app::view::viewer_ime::ime;

/// Copy, cut and paste.
///
/// Copying is allowed everywhere — the render side is for reading — but cut and paste
/// change the document, so they obey `editable`.
pub(crate) fn clipboard(ui: &egui::Ui, doc: &mut Doc, editable: bool) -> bool {
    let mut changed = false;
    let mut copy: Option<String> = None;
    let mut cut = false;
    for event in ui.input(|input| input.events.clone()) {
        match event {
            egui::Event::Copy => copy = doc.selected_text(),
            egui::Event::Cut => {
                copy = doc.selected_text();
                cut = editable;
            }
            egui::Event::Paste(text) if editable => {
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
    indent: Option<&str>,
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
        // Each key carries the modifiers it was pressed with: a test's `RawInput` has no
        // `ModifiersChanged` event, and the chord table has to read the chord off the key itself.
        let keys: Vec<(egui::Key, egui::Modifiers)> = input
            .events
            .iter()
            .filter_map(|event| match event {
                egui::Event::Key { key, pressed: true, modifiers, .. } => Some((*key, *modifiers)),
                _ => None,
            })
            .collect();
        let page = (ui.max_rect().height() / row_h).floor().max(1.0) as usize;
        (texts, keys, input.modifiers, page)
    });

    // Decide before feeding (the key that switches to inserting must not also be typed): in
    // normal mode the translator owns the keys, in insert mode it only watches for Escape.
    if crate::app::helix_run::enabled(ui.ctx()) {
        let normal = crate::app::helix_run::modal(ui.ctx());
        changed |= crate::app::helix_run::keys(ui, doc);
        if normal {
            // hx's `C-b`/`C-f` page the cursor, `C-u`/`C-d` half a page.
            changed |= crate::app::helix_page::keys(ui, doc, page);
            return changed;
        }
    }

    // One source of truth per character: when this frame's text came from the IME, the
    // platform's plain text event carries the same characters again.
    let ime_owns_text = doc.ime_owns_text();
    // A paste already carries its characters; the platform's text event repeats them.
    let pasted =
        ui.input(|input| input.events.iter().any(|event| matches!(event, egui::Event::Paste(_))));
    for text in texts {
        if modifiers.command || ime_owns_text || pasted {
            if std::env::var_os("JUST_OPEN_IME_LOG").is_some() {
                eprintln!("[input] text {text:?} skipped (ime owns this frame)");
            }
            continue;
        }
        if std::env::var_os("JUST_OPEN_IME_LOG").is_some() {
            eprintln!("[input] text {text:?} inserted");
        }

        if editable {
            // hx types at every selection; with one selection this falls through to the ordinary
            // single-caret path, which is what the rest of the editor expects.
            if !crate::app::helix_insert::typing(ui.ctx(), doc, &text) {
                // A closing bracket typed at the margin gives one level back before it lands.
                crate::app::auto_indent::before_typing(doc, &text, indent);
                crate::app::auto_pair::type_text(doc, &text);
            }
            // `.` types this again, so it has to be remembered while insert mode is open.
            crate::app::helix_insert::typed(ui.ctx(), &text);
            // A recording keeps the same characters, so a replayed `c …` types them again.
            crate::app::helix_macro::record_text(ui.ctx(), &text);
            changed = true;
        }
    }

    changed |= clipboard(ui, doc, editable);
    // No `doc.text()` in a logging path: it copies the whole document, which on a mapped 500 MB
    // file cost ~900 ms every frame — the measurement was measuring itself.
    let (line, column) = doc.line_col(doc.caret());
    for (key, spelled) in keys {
        // In insert mode hx binds its own keys, and they win over the platform's shortcuts:
        // `Ctrl-w` deletes a word instead of closing the window, `Ctrl-d` deletes a character
        // instead of paging. Read before the classic `command` skip for exactly that reason.
        if editable
            && crate::app::helix_run::current_mode(ui.ctx()) == crate::app::helix::Mode::Insert
            && crate::app::helix_insert_keys::chord(ui.ctx(), doc, key, spelled, indent)
        {
            changed = true;
            continue;
        }
        if modifiers.command {
            // Undo and redo belong to the action layer (`handle_keys`), which runs earlier in the
            // frame and already owns those keys; handling them here undid two transactions a press.
            if key == egui::Key::A {
                doc.select_all();
            }
            continue;
        }
        match key {
            // hx edits at every selection; one selection falls back to the single-caret helpers.
            egui::Key::Backspace | egui::Key::Delete if editable => {
                changed |= crate::app::helix_insert::key(ui.ctx(), doc, key, indent);
            }
            egui::Key::Enter if !block_enter && editable => {
                if !crate::app::helix_insert::enter(ui.ctx(), doc, indent) {
                    crate::app::auto_indent::enter(doc, indent);
                }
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
    // Insert-mode edits move the buffer's caret; publishing it here keeps the one selection the
    // drawing side reads saying exactly what the buffer says, so the block cannot freeze.
    crate::app::helix_run::publish_caret(ui.ctx(), doc);
    changed
}

/// What a pointer frame does to the selection.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PointerMove {
    /// Put the caret (and the anchor) where the pointer went, starting a new selection.
    Anchor,
    /// Take the selection's moving end to the pointer, keeping the anchor.
    Extend,
}

/// What this pointer frame means: a press anchors, every later frame with the button down grows.
///
/// The press has to anchor even when the pointer is already down, because egui only calls a
/// gesture a drag after six pixels. Extending from the second dragged frame on — the old rule —
/// left nothing anchored at the press, so the selection started where the threshold passed and
/// the character the reader pressed on was never in it.
fn pointer_move(shift: bool, pressed: bool, down: bool) -> Option<PointerMove> {
    if pressed {
        return Some(if shift { PointerMove::Extend } else { PointerMove::Anchor });
    }
    down.then_some(PointerMove::Extend)
}

#[test]
fn a_read_only_viewer_copies_but_does_not_paste() {
    // Selection and copy are reading, so they keep working; only the mutations are refused.
    let mut doc = Doc::new("abc\ndef".to_owned());
    doc.select_all();
    let context = egui::Context::default();
    let input = egui::RawInput { events: vec![egui::Event::Copy], ..Default::default() };
    let mut copied = false;
    let frame =
        crate::test_frame::run(&context, input, |ui| copied = clipboard(ui, &mut doc, false));
    assert!(!copied, "copy is not a change");
    let to_clipboard = frame.platform_output.commands.iter().find_map(|command| match command {
        egui::OutputCommand::CopyText(text) => Some(text.clone()),
        _ => None,
    });
    assert!(
        to_clipboard.is_some_and(|text| text.contains("abc")),
        "a read-only viewer still copies"
    );

    let input =
        egui::RawInput { events: vec![egui::Event::Paste("xyz".to_owned())], ..Default::default() };
    let mut changed = false;
    let _ = crate::test_frame::run(&context, input, |ui| changed = clipboard(ui, &mut doc, false));
    assert!(!changed, "a read-only viewer ignores a paste");
    assert!(!doc.slice(0, doc.len()).contains("xyz"), "the text is untouched");
}

#[test]
fn a_mapped_document_reaches_its_last_row() {
    // The last row of a mapped file is addressable straight from the index: no rope, no copy.
    let dir = std::env::temp_dir().join("just-open-mapped-keys");
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("keys.txt");
    std::fs::write(&path, "one\ntwo\nthree\n").expect("sample");
    let mapped = crate::app::mapped::Mapped::open(&path).expect("map");
    mapped.wait();
    let mut doc = Doc::from_mapped(std::sync::Arc::new(mapped));

    doc.move_caret(doc.len(), false);
    assert_eq!(doc.caret(), doc.len());
    assert_eq!(doc.line_col(doc.caret()).0, doc.line_count() - 1, "the last row");
    assert_eq!(doc.offset_of_last_row(), 14, "the empty last row starts at the end of the file");
}

// The tests live beside this file: the input surface is large enough to fill it.
#[cfg(test)]
#[path = "input_tests.rs"]
mod tests;
