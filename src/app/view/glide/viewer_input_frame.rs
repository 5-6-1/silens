//! One frame of input: the completion list, the editor's own keys, and what they changed.
//!
//! Kept out of `viewer.rs` so the drawing code stays about pixels. The order matters and is the
//! reason this is one function: the popup takes its keys *out of the frame* before the editor
//! reads them, then typing is measured after the editor has run, because "the document changed"
//! is what opens the list.

use super::viewer_settings::ViewSettings;
use crate::app::doc::Doc;
use crate::configure::plain::{Applied, apply};

/// What one frame of input did.
pub(crate) struct Outcome {
    pub(crate) applied: Applied,
    /// The row window the painter must use, decided here because input moves the caret.
    pub(crate) long: Option<(usize, usize, usize, f32)>,
}

/// Run this frame's input, and offer completion after it.
pub(crate) fn run(
    ui: &egui::Ui, doc: &mut Doc, id: usize, settings: &mut ViewSettings<'_>,
    geometry: &super::viewer_hit::Canvas, follow: bool, metrics: super::wrap::Metrics,
) -> Outcome {
    // The session belongs to the tab's configuration instance; lend it to this frame and put
    // it back before returning, so the rest of the frame can borrow `settings` freely.
    let mut session = settings.session.take();
    let helix_on = session.as_deref().is_some_and(super::helix_run::enabled);
    let inserting = helix_on
        && super::helix_state::frame_mode(session.as_deref()) == super::helix::Mode::Insert;
    let follow_caret =
        follow.then(|| doc.line_col(super::helix_state::frame_caret(session.as_deref(), doc)));
    let long = super::row_width::long_row(
        settings,
        doc,
        geometry.first,
        geometry.last,
        metrics,
        geometry.x_offset,
        follow_caret,
    );
    let symbols = settings.symbols;
    let keywords = settings.keywords;
    let mut changed = false;
    // `Ctrl-x` reaches the window as a cut event: egui-winit rewrites it before any code sees a
    // key (`is_cut_command` asks for Ctrl with no shift). In insert mode that chord is hx's
    // completion, not the clipboard, so the event is taken here and the list is asked for.
    if settings.editable && settings.complete.is_some() && inserting {
        let facts = crate::configure::input_facts::InputFacts::capture(ui.ctx());
        if facts.any_event(|event| matches!(event, crate::configure::input::InputEvent::Cut)) {
            facts.retain(|event| !matches!(event, crate::configure::input::InputEvent::Cut));
            if let Some(session) = session.as_deref_mut() {
                super::helix_insert_keys::want_completion(session);
            }
        }
    }
    // While the list is open it owns Up/Down/Enter/Tab/Escape: taking the events out of the
    // frame is what stops Enter from breaking the line under a candidate.
    if settings.editable
        && let Some(popup) = settings.complete.as_deref_mut()
        && popup.open
    {
        match super::complete_keys::take_keys(ui) {
            super::complete_keys::Action::Step(delta) => popup.step(delta),
            super::complete_keys::Action::Accept => changed = popup.accept(doc),
            super::complete_keys::Action::Close => {
                popup.close();
                // One Escape ends inserting, whether or not a list was open — and it has to end
                // it the way every other Escape does: the recording keeps it, and the edit it
                // ends is closed here, because `take_keys` removed the key from the frame and
                // the translator (which usually closes the session) never sees it. Left open,
                // the next typing joins the same undo step and one `u` takes back both.
                if let Some(session) = session.as_deref_mut() {
                    super::helix_macro::record_escape(session);
                    super::helix_run::leave_insert(session);
                }
                doc.end_session();
            }
            super::complete_keys::Action::Nothing => {}
        }
    }
    let applied = match session.as_deref_mut() {
        Some(session) => apply(
            ui,
            session,
            doc,
            &crate::configure::plain::Frame {
                canvas: crate::app::view::viewer_hit::Canvas { long, ..geometry.clone() },
                editable: settings.editable,
                block_enter: settings.block_enter,
                indent: settings.indent,
                attach_menu: crate::app::ui::context_menu::attach,
            },
            settings.mapping(),
            id,
        ),
        None => Applied::default(),
    };
    // Typing does not come back through `Applied`: the keyboard handler writes into the model
    // and nothing reports it. The model's own flag is the one honest answer, and it is taken
    // here so both the list and the dirty check see the same frame.
    let mut applied = applied;
    let request = session.as_deref_mut().and_then(|session| session.history_request.take());
    if let Some(undo) = request {
        applied.menu = Some(if undo { crate::Action::Undo } else { crate::Action::Redo });
    }
    if doc.take_changed() {
        applied.changed = true;
    }
    let touched = changed || applied.changed;
    // Typing opens the list; the shortcut opens it when nothing was typed. A list that no longer
    // covers the word under the caret is closed first: moving the caret with the arrows or a click
    // leaves the popup pointing at a word that is no longer there, and it used to stay until the
    // next keystroke.
    // hx opens no completion list in normal or select mode: `d` there deletes a selection, and a
    // list of words nobody is typing is noise. The list belongs to Insert mode only.
    let composing = !helix_on || inserting;
    if settings.editable
        && composing
        && let Some(popup) = settings.complete.as_deref_mut()
    {
        if popup.open && !popup.still_covers(doc) {
            popup.close();
        }
        let asked = super::complete_keys::asked(ui, session.as_deref_mut());
        // Undo and redo move text the reader did not type. A list opened by them is a list
        // about a word nobody just wrote, so that frame closes it instead of offering one.
        if popup.suppressed {
            popup.close();
            popup.suppressed = false;
        } else if touched || asked {
            super::complete::offer(popup, doc, symbols.iter().map(String::as_str), keywords, asked);
        }
    }
    settings.session = session;
    Outcome { applied, long }
}
