//! The keyboard, the clipboard, and the IME: everything that types into a document.

use super::doc::{Doc, TextEdit};
use super::{auto_indent, auto_pair, multi};
use crate::configure::input_facts::InputFacts;
use crate::configure::plain::keys::{
    helix, helix_insert, helix_insert_keys, helix_macro, helix_page, helix_run,
};
// The canvas is the geometry a click resolves against; it lives in `viewer_hit`.
pub(crate) use super::viewer_hit::Canvas;

// Where a click lands lives in `pointer`, beside the pointer helpers it reads.

// The IME path lives in `viewer_ime`, beside the document hooks it calls.

/// Whether the pointer over the text surface should look like a text cursor.
///
/// A held button counts as being over the text: egui stops calling a widget hovered while a drag
/// is in flight, so checking the hover alone made the cursor flip back to the arrow between
/// frames while a selection was being dragged.
pub(super) fn shows_text_cursor(over_the_text: bool, held: bool, in_gutter: bool) -> bool {
    (over_the_text || held) && !in_gutter
}

/// Whether a selection is being dragged right now: the frame then keeps the I-beam even on passes
/// that never reach the body (each pass has its own platform output, so a skipped body blinked).
pub(crate) fn dragging_text(session: &super::session::PlainSession) -> bool {
    session.text_drag
}
pub(crate) use super::ime;

/// Copy, cut and paste.
///
/// Copying is allowed everywhere — the render side is for reading — but cut and paste
/// change the document, so they obey `editable`.
pub(crate) fn clipboard(input: &InputFacts<'_>, doc: &mut Doc, editable: bool) -> bool {
    let mut changed = false;
    let mut copy: Option<String> = None;
    let mut cut = false;
    for event in input.events().iter() {
        match event {
            crate::configure::input::InputEvent::Copy => copy = doc.selected_text(),
            crate::configure::input::InputEvent::Cut => {
                copy = doc.selected_text();
                cut = editable;
            }
            crate::configure::input::InputEvent::Paste(text) if editable => {
                let (from, to) = doc.selection().unwrap_or((doc.caret(), doc.caret()));
                let _ = doc.commit_current(&[TextEdit::new(from, to, text.as_str())]);
                changed = true;
            }
            _ => {}
        }
    }
    if let Some(text) = copy {
        input.copy_text(text);
        if cut {
            if let Some((from, to)) = doc.selection() {
                let _ = doc.commit_current(&[TextEdit::new(from, to, "")]);
            }
            changed = true;
        }
    }
    changed
}

/// Apply this frame's keyboard input to the document. Returns whether it changed.
pub(crate) fn keyboard(
    ui: &egui::Ui, session: &mut super::session::PlainSession, doc: &mut Doc, row_h: f32,
    block_enter: bool, editable: bool, indent: Option<&str>,
) -> bool {
    let input = InputFacts::capture(ui.ctx());
    let mut changed = false;
    let (texts, keys, modifiers) = {
        let events = input.events();
        let texts: Vec<String> = events
            .iter()
            .filter_map(|event| match event {
                crate::configure::input::InputEvent::Text(text) => Some(text.clone()),
                _ => None,
            })
            .collect();
        // Each key carries the modifiers it was pressed with: a test's `RawInput` has no
        // `ModifiersChanged` event, and the chord table has to read the chord off the key itself.
        let keys: Vec<(egui::Key, egui::Modifiers)> = events
            .iter()
            .filter_map(|event| match event {
                crate::configure::input::InputEvent::Key { key, pressed: true, modifiers } => {
                    Some(((*key).into(), (*modifiers).into()))
                }
                _ => None,
            })
            .collect();
        (texts, keys, input.modifiers())
    };
    let page = (ui.max_rect().height() / row_h).floor().max(1.0) as usize;

    // Escape folds the ordinary table's extra cursors back into one. Nothing else in that table
    // asks for Escape, and hx reads its own.
    if !multi::extras(doc).is_empty() && input.pressed(egui::Key::Escape) {
        multi::clear(doc);
    }
    // Decide before feeding (the key that switches to inserting must not also be typed): in
    // normal mode the translator owns the keys, in insert mode it only watches for Escape.
    if helix_run::enabled(session) {
        let normal = helix_run::modal(session);
        changed |= helix_run::keys(ui.ctx(), session, doc);
        if normal {
            // hx's `C-b`/`C-f` page the cursor, `C-u`/`C-d` half a page.
            changed |= helix_page::keys(&input, doc, page);
            return changed;
        }
    }

    // One source of truth per character: when this frame's text came from the IME, the
    // platform's plain text event carries the same characters again.
    let ime_owns_text = doc.ime_owns_text();
    // A paste already carries its characters; the platform's text event repeats them.
    let pasted =
        input.any_event(|event| matches!(event, crate::configure::input::InputEvent::Paste(_)));
    let gate = super::text_gate::text_gate(modifiers.command, ime_owns_text, pasted);
    for text in texts {
        if gate.skips() {
            if std::env::var_os("SILENS_IME_LOG").is_some() {
                eprintln!("[input] text {text:?} skipped ({gate:?})");
            }
            continue;
        }
        if std::env::var_os("SILENS_IME_LOG").is_some() {
            eprintln!("[input] text {text:?} inserted");
        }

        if editable {
            // The ordinary table's own extra cursors type first; with none this is false and the
            // single-caret path below runs exactly as it always did.
            let done = multi::type_text(doc, &text);
            // hx types at every selection; with one selection this falls through to the ordinary
            // single-caret path, which is what the rest of the editor expects.
            if !done && !helix_insert::typing(session, doc, &text) {
                // A closing bracket typed at the margin gives one level back before it lands.
                auto_indent::before_typing(doc, &text, indent);
                auto_pair::type_text(doc, &text);
            }
            // `.` types this again, so it has to be remembered while insert mode is open.
            helix_insert::typed(session, &text);
            // A recording keeps the same characters, so a replayed `c …` types them again.
            helix_macro::record_text(session, &text);
            changed = true;
        }
    }

    changed |= clipboard(&input, doc, editable);
    // No `doc.text()` in a logging path: it copies the whole document, which on a mapped 500 MB
    // file cost ~900 ms every frame — the measurement was measuring itself.
    let (line, column) = doc.line_col(doc.caret());
    for (key, spelled) in keys {
        // In insert mode hx binds its own keys, and they win over the platform's shortcuts:
        // `Ctrl-w` deletes a word instead of closing the window, `Ctrl-d` deletes a character
        // instead of paging. Read before the classic `command` skip for exactly that reason.
        let chord_claimed = editable
            && helix_run::current_mode(session) == helix::Mode::Insert
            && helix_insert_keys::chord(session, doc, key, spelled, indent);
        // `Ctrl-d` takes the next occurrence of what is selected, once the table is not hx's. The
        // chord is read off the key itself: a test's frame carries no `ModifiersChanged`, and the
        // window's own table has no other use for this chord.
        let select_next = key == egui::Key::D
            && (spelled.command || modifiers.command)
            && editable
            && !helix_run::enabled(session);
        match super::key_route::key_route(chord_claimed, select_next, modifiers.command) {
            super::key_route::KeyRoute::HelixChord => {
                changed = true;
                continue;
            }
            super::key_route::KeyRoute::SelectNext => {
                multi::select_next(doc);
                changed = true;
                continue;
            }
            super::key_route::KeyRoute::Command => {
                // Undo and redo belong to the action layer (`handle_keys`), which runs earlier in
                // the frame and already owns those keys; handling them here undid two transactions
                // a press.
                if key == egui::Key::A {
                    doc.select_all();
                }
                continue;
            }
            super::key_route::KeyRoute::Edit => {}
        }
        match key {
            // hx edits at every selection; one selection falls back to the single-caret helpers.
            egui::Key::Backspace | egui::Key::Delete if editable => {
                let many = if key == egui::Key::Backspace {
                    multi::backspace(doc)
                } else {
                    multi::delete(doc)
                };
                if many {
                    changed = true;
                } else {
                    changed |= helix_insert::key(session, doc, key, indent);
                }
            }
            egui::Key::Enter if !block_enter && editable => {
                if !multi::enter(doc) && !helix_insert::enter(session, doc, indent) {
                    auto_indent::enter(doc, indent);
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
    helix_run::publish_caret(session, doc);
    changed
}

/// What a pointer frame does to the selection.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum PointerMove {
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
pub(super) fn pointer_move(shift: bool, pressed: bool, down: bool) -> Option<PointerMove> {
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
    let frame = crate::test_frame::run(&context, input, |ui| {
        copied = clipboard(&InputFacts::capture(ui.ctx()), &mut doc, false);
    });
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
    let _ = crate::test_frame::run(&context, input, |ui| {
        changed = clipboard(&InputFacts::capture(ui.ctx()), &mut doc, false);
    });
    assert!(!changed, "a read-only viewer ignores a paste");
    assert!(!doc.slice(0, doc.len()).contains("xyz"), "the text is untouched");
}

#[test]
fn a_mapped_document_reaches_its_last_row() {
    // The last row of a mapped file is addressable straight from the index: no rope, no copy.
    let dir = std::env::temp_dir().join("silens-mapped-keys");
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("keys.txt");
    std::fs::write(&path, "one\ntwo\nthree\n").expect("sample");
    let mapped = crate::mapped::Mapped::open(&path).expect("map");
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
