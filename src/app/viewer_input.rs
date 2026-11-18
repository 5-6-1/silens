//! The keyboard, the clipboard, and the IME: everything that types into a document.

use egui::Rect;

use super::doc::Doc;
// The canvas is the geometry a click resolves against; it lives in `viewer_hit`.
pub(crate) use super::viewer_hit::Canvas;

/// Where the rows are on screen, so a click can be turned into a caret position.
///
/// Click, drag, and double-click, plus the right-click menu. The first answer is how many rows
/// to scroll for a drag that left the view; the second is the menu item the reader picked.
pub(crate) fn pointer(
    ui: &egui::Ui, doc: &mut Doc, canvas: &Canvas, map: super::mapping::Mapping<'_>, id: usize,
) -> (Option<i32>, Option<crate::Action>) {
    let response = ui.interact(
        canvas.clip,
        ui.make_persistent_id(("view-click", id)),
        egui::Sense::click_and_drag(),
    );
    // Tab belongs to the text, not to egui's walk between widgets. egui decides to move focus on
    // Tab before any application code runs, so filtering the event later is too late: the surface
    // lost the keyboard and the reader had to click back in before indenting a line. The filter
    // has to be re-set every frame, and it only sticks while this widget holds the focus.
    ui.memory_mut(|memory| {
        memory.set_focus_lock_filter(
            response.id,
            egui::EventFilter { tab: true, ..Default::default() },
        );
    });
    // The menu hangs off the widget that already owns the text: a second widget over the same
    // rectangle would take the primary clicks away from this one, and the caret would stop
    // moving.
    let menu = super::context_menu::attach(&response);
    let Some(pointer) = ui.input(|input| input.pointer.interact_pos()) else {
        return (None, menu);
    };
    let shift = ui.input(|input| input.modifiers.shift);
    // Over text the pointer is an I-beam; that is how a reader knows it can be placed.
    // The gutter is not text: a click there folds (the fold gutter sets its own cursor) and must
    // leave the caret where the reader put it last.
    let in_gutter = pointer.x < canvas.gutter;
    if response.hovered() && !in_gutter {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
    }
    if in_gutter {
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
    // A right click picks the place it happened, the way it does in an editor: the menu then acts
    // on the word under the pointer rather than on wherever the caret was left.
    if response.secondary_clicked() {
        let index = canvas.index_at(ui, doc, map, pointer.y, pointer.x);
        // Right-clicking inside a selection keeps it: the menu's copy and cut are about that text.
        let inside = doc.selection().is_some_and(|(from, to)| from <= index && index <= to);
        if !inside {
            doc.move_caret(index, false);
        }
    }
    if response.clicked() || response.dragged() {
        response.request_focus();
        let index = canvas.index_at(ui, doc, map, pointer.y, pointer.x);
        doc.move_caret(
            index,
            extends_selection(shift, response.dragged(), response.drag_started()),
        );
    }
    // A drag that leaves the view keeps scrolling: the further out, the faster.
    if response.dragged() {
        return (super::viewer_hit::scroll_rows(canvas, pointer.y), menu);
    }
    (None, menu)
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

    // Decide before feeding (the key that switches to inserting must not also be typed): in
    // normal mode the translator owns the keys, in insert mode it only watches for Escape.
    if super::helix_run::enabled(ui.ctx()) {
        let normal = super::helix_run::modal(ui.ctx());
        changed |= super::helix_run::keys(ui, doc);
        if normal {
            // hx's `C-b`/`C-f` page the cursor, `C-u`/`C-d` half a page.
            changed |= super::helix_page::keys(ui, doc, page);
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
            if !super::helix_insert::typing(ui.ctx(), doc, &text) {
                // A closing bracket typed at the margin gives one level back before it lands.
                super::auto_indent::before_typing(doc, &text, indent);
                super::auto_pair::type_text(doc, &text);
            }
            // `.` types this again, so it has to be remembered while insert mode is open.
            super::helix_insert::typed(ui.ctx(), &text);
            // A recording keeps the same characters, so a replayed `c …` types them again.
            super::helix_macro::record_text(ui.ctx(), &text);
            changed = true;
        }
    }

    changed |= clipboard(ui, doc, editable);
    // No `doc.text()` in a logging path: it copies the whole document, which on a mapped 500 MB
    // file cost ~900 ms every frame — the measurement was measuring itself.
    let (line, column) = doc.line_col(doc.caret());
    for key in keys {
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
                changed |= super::helix_insert::key(ui.ctx(), doc, key, indent);
            }
            egui::Key::Enter if !block_enter && editable => {
                if !super::helix_insert::enter(ui.ctx(), doc, indent) {
                    super::auto_indent::enter(doc, indent);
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
    changed
}

/// Whether this pointer frame moves the selection's end or moves the whole selection.
///
/// The frame a drag *starts* owns its anchor: without this a tab that opened with the caret at
/// 0 selected 0..B when the reader dragged A→B, because every dragged frame extended from the
/// old anchor. Shift and a continuing drag both extend; a new press never does.
fn extends_selection(shift: bool, dragged: bool, drag_started: bool) -> bool {
    shift || (dragged && !drag_started)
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
#[path = "viewer_input_tests.rs"]
mod tests;
