//! Where a click lands: press, drag, double-click, right click, and Ctrl-click for navigation.

use super::input::{Canvas, PointerMove, pointer_move, shows_text_cursor};
use super::pointer_gesture::{PointerFrame, PointerGesture, classify};
use super::session;
use super::{Doc, Mapping, multi, viewer_hit};

pub(crate) fn pointer(
    ui: &egui::Ui, doc: &mut Doc, canvas: &Canvas, map: Mapping<'_>, id: usize,
    attach_menu: fn(&egui::Response) -> Option<crate::Action>,
) -> (Option<i32>, Option<crate::Action>) {
    let response = ui.interact(
        canvas.clip,
        ui.make_persistent_id(("view-click", id)),
        egui::Sense::click_and_drag(),
    );
    // Every key the editor reads belongs to the text, not to egui's walk between widgets: egui
    // decides to move focus before any application code runs, so arrows and Escape would hand the
    // keyboard to a toolbar button and the next keystrokes would vanish until the page is clicked
    // again. The filter must be re-set every frame, while we hold focus.
    ui.memory_mut(|memory| {
        memory.set_focus_lock_filter(
            response.id,
            egui::EventFilter {
                tab: true,
                horizontal_arrows: true,
                vertical_arrows: true,
                escape: true,
            },
        );
        // egui has already read this frame's keys before the filter above could be stored (the
        // first frame after a click gained focus, or any frame that re-requested it). Drop the
        // direction it latched for those keys; the text handles its own arrows and Escape.
        if memory.has_focus(response.id) {
            memory.move_focus(egui::FocusDirection::None);
        }
    });
    // The menu hangs off the widget that owns the text: a second one over the same rectangle would
    // take the primary clicks away and the caret would stop moving.
    let menu = attach_menu(&response);
    // Only the primary button drags text: `is_pointer_button_down_on` is true for any button.
    let down =
        response.is_pointer_button_down_on() && ui.input(|input| input.pointer.primary_down());
    // Over text the pointer is an I-beam; the gutter is not text, and a drag keeps it while held.
    let held = session::with(ui.ctx(), |session| session.text_drag);
    let pointer = ui.input(|input| input.pointer.interact_pos().or(input.pointer.latest_pos()));
    // Geometry, not hover bookkeeping: `contains_pointer` blinks false for a frame after release.
    let over_the_text = pointer.is_some_and(|at| canvas.clip.contains(at) && at.x >= canvas.gutter);
    let pressed = ui.input(|input| input.pointer.primary_pressed());
    let primary_down = ui.input(|input| input.pointer.primary_down());
    let command = ui.input(|input| {
        input.modifiers.command
            || input.modifiers.ctrl
            || input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::PointerButton {
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers,
                        ..
                    } if modifiers.command || modifiers.ctrl
                )
            })
    });
    let dragging = down && (held || (pressed && over_the_text));
    session::with(ui.ctx(), |session| session.text_drag = dragging);
    if shows_text_cursor(over_the_text, dragging, pointer.is_some_and(|at| at.x < canvas.gutter)) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
    }
    let Some(pointer) = pointer else { return (None, menu) };
    // Ctrl-click is an ordinary click plus a definition probe. The press below still places the
    // caret as usual; until the button is released (or a real drag starts), skip the held frames
    // that would otherwise turn a little pointer jitter into an extending selection.
    let requested = session::with(ui.ctx(), |session| session.pointer_jump_requested);
    let mut issued = false;
    let frame = PointerFrame {
        command,
        pressed,
        primary_down,
        clicked: response.clicked(),
        double_clicked: response.double_clicked(),
        secondary_clicked: response.secondary_clicked(),
        over_text: over_the_text,
        requested,
        dragged: response.dragged(),
    };
    let gesture = classify(frame);
    if gesture == PointerGesture::NavigationProbe {
        let index = canvas.index_at(ui, doc, map, pointer.y, pointer.x);
        if !ui.memory(|memory| memory.has_focus(response.id)) {
            response.request_focus();
        }
        session::with(ui.ctx(), |session| {
            session.pointer_jump = Some(index);
            session.pointer_jump_requested = true;
        });
        issued = true;
    }
    if !issued && gesture == PointerGesture::Cancel {
        session::with(ui.ctx(), |session| session.pointer_jump_requested = false);
    }
    if (command || requested) && primary_down && !pressed && !response.dragged() {
        return (None, menu);
    }
    let shift = ui.input(|input| input.modifiers.shift);
    if pointer.x < canvas.gutter {
        return (None, menu);
    }
    if gesture == PointerGesture::DoubleClick {
        let index = canvas.index_at(ui, doc, map, pointer.y, pointer.x);
        if let Some((from, to)) = doc.word_at(index) {
            // The selection is the truth the block is drawn from, so the pointer hands the span
            // to the translator instead of moving the buffer's caret behind its back.
            if !super::keys::helix_state::place_span(ui.ctx(), doc, from, to) {
                doc.move_caret(from, false);
                doc.move_caret(to, true);
            }
        }
        return (None, menu);
    }
    // A right click picks the place it happened, so the menu acts on the word under the pointer.
    if gesture == PointerGesture::RightClick {
        let index = canvas.index_at(ui, doc, map, pointer.y, pointer.x);
        // Right-clicking inside a selection keeps it: the menu's copy and cut are about that text.
        let inside = doc.selection().is_some_and(|(from, to)| from <= index && index <= to);
        if !inside && !super::keys::helix_state::place_pointer(ui.ctx(), doc, index, false) {
            doc.move_caret(index, false);
        }
        // The click did all the placing it was going to do. Falling through to the extend branch
        // below made every right click select from the old caret to the pointer.
        return (None, menu);
    }
    let pressed_now = ui.input(|input| input.pointer.primary_pressed());
    if let Some(step) = pointer_move(shift, pressed_now && response.contains_pointer(), down) {
        // Re-requesting focus from a widget that already owns it installs a fresh, unfiltered
        // `FocusWidget`, wiping the lock set above. Only ask when the focus is somewhere else.
        if !ui.memory(|memory| memory.has_focus(response.id)) {
            response.request_focus();
        }
        let index = canvas.index_at(ui, doc, map, pointer.y, pointer.x);
        // A plain click is one cursor again, the way it is in every other editor.
        if step == PointerMove::Anchor {
            multi::clear(doc);
        }
        let extend = matches!(step, PointerMove::Extend);
        if !super::keys::helix_state::place_pointer(ui.ctx(), doc, index, extend) {
            doc.move_caret(index, extend);
        }
    }
    // A drag that leaves the view keeps scrolling: the further out, the faster.
    if gesture == PointerGesture::Drag {
        return (viewer_hit::scroll_rows(canvas, pointer.y), menu);
    }
    (None, menu)
}
