//! The plain view's per-tab session: the state its key layer keeps between frames.
//!
//! It belongs to the tab's configuration instance (the plain renderer, or the Markdown page that
//! draws a plain source side): the instance holds a shared handle to the session for its whole
//! life, rather than lending the session to egui and taking it back every frame. Two tabs can
//! never read each other's cursors, registers or mode, and a configuration switch drops the old
//! handle with its instance. During a frame the shell points a slot beside the context at the
//! active tab's handle, because key handlers and drawing helpers receive `&Context` rather than
//! the instance; [`with`] locks the session behind that handle. A context that never receives a
//! handle (a bare context in a unit test) creates its own default handle in the slot.
//!
//! Accessors inside [`with`] must only touch the session they are handed. The closure runs under
//! egui's data lock, so calling another `ctx.data`/`with` from inside it would try to take the
//! same lock twice.

use std::sync::{Arc, Mutex};

use crate::configure::plain::keys::helix::Helix;
use crate::configure::plain::keys::helix_burst::Burst;
use crate::configure::plain::keys::helix_jump::Jumps;
use crate::configure::plain::keys::helix_macro::Macros;
use crate::configure::plain::keys::helix_menu::Menu;
use crate::configure::plain::keys::helix_register::Registers;
use crate::configure::plain::keys::helix_repeat::Last;
use crate::configure::plain::keys::helix_search;
use crate::fold_op::FoldOp;

/// Language features the active editor can offer in the text's right-click menu.
#[derive(Clone, Copy, Default)]
pub(crate) struct SemanticMenu {
    pub(crate) ready: bool,
    pub(crate) has_selection: bool,
}
use crate::configure::plain::keys::{
    helix_command, helix_label, helix_match, helix_picker, helix_select,
};

/// State the plain key layer keeps for one open tab between frames.
#[derive(Clone, Default)]
pub(crate) struct PlainSession {
    /// Whether helix keys are enabled for this tab.
    pub(crate) helix_enabled: bool,
    /// The translator's mode, selections and pending keys.
    pub(crate) helix: Helix,
    /// The search prompt, the last search and the message for the prompt row.
    pub(crate) search: helix_search::State,
    /// The prefix card that is open this frame, if any.
    pub(crate) menu: Option<Menu>,
    /// The motion `Alt-.` would run again, once one has run in this tab.
    pub(crate) repeat: Option<Last>,
    /// Macro recording and the registers currently replaying.
    pub(crate) macros: Macros,
    /// The presses of a burst that still wait for the next pass.
    pub(crate) burst: Burst,
    /// The registers this tab wrote and the name `"` is waiting on.
    pub(crate) registers: Registers,
    /// The line-comment token published for this tab's file.
    pub(crate) comment_token: Option<&'static str>,
    /// The indentation unit published for this tab's file.
    pub(crate) indent_unit: Option<&'static str>,
    /// This tab's jumplist.
    pub(crate) jumps: Jumps,
    /// The tab index published for jump entries.
    pub(crate) jump_tab: usize,
    /// The tab a jump asked the window to show.
    pub(crate) jump_request: Option<usize>,
    /// The fold the keys asked the view to apply.
    pub(crate) fold_request: Option<FoldOp>,
    /// The buffer switch `gn` / `gp` asked the window for.
    pub(crate) tab_request: Option<bool>,
    /// Whether the next drawn frame should centre the caret.
    pub(crate) centre_request: bool,
    /// Whether the primary button is dragging a text selection.
    pub(crate) text_drag: bool,
    /// Whether the current press already asked for a definition probe.
    pub(crate) pointer_jump_requested: bool,
    /// The byte a Ctrl-click asked the next language tick to resolve.
    pub(crate) pointer_jump: Option<usize>,
    /// The selection prompt `s`/`S`/`K` opened in this tab.
    pub(crate) select_prompt: Option<helix_select::Prompt>,
    /// The match-mode prefix this tab is waiting on.
    pub(crate) match_stage: Option<helix_match::Stage>,
    /// The file picker card this tab has open.
    pub(crate) picker: Option<helix_picker::Picker>,
    /// The file the picker chose for this tab.
    pub(crate) picked_path: Option<std::path::PathBuf>,
    /// The word labels `gw` is waiting on.
    pub(crate) labels: Option<helix_label::Labels>,
    /// The command line `:` opened in this tab.
    pub(crate) command_prompt: Option<helix_command::Prompt>,
    /// The command Enter parsed, waiting for the App to run it.
    pub(crate) pending_command: Option<helix_command::Command>,
    /// Whether `Ctrl-r` asked for a register name.
    pub(crate) wants_register: bool,
    /// Whether `Ctrl-x` asked for the completion list.
    pub(crate) wants_completion: bool,
    /// Rows a key asked the viewer to scroll on its next paint.
    pub(crate) scroll_rows: f32,
    /// Whether the active tab owns the next whole-workspace undo step.
    pub(crate) claims_undo: bool,
    /// Whether the active tab owns the next whole-workspace redo step.
    pub(crate) claims_redo: bool,
    /// A whole-workspace undo (`true`) or redo (`false`) step requested by this tab's key layer.
    pub(crate) history_request: Option<bool>,
    /// Language features the active editor can offer in its right-click menu.
    pub(crate) lsp_menu: SemanticMenu,
}

fn slot() -> egui::Id {
    egui::Id::unique("silens/plain-session-handle")
}

/// The shared handle a configuration instance keeps for its plain key session.
pub(crate) type SharedSession = Arc<Mutex<PlainSession>>;

/// A fresh, empty session handle for cases with no configuration instance behind them.
pub(crate) fn empty() -> SharedSession {
    Arc::new(Mutex::new(PlainSession::default()))
}

/// The handle this context currently points at, creating an empty one when none was installed.
fn handle(ctx: &egui::Context) -> SharedSession {
    ctx.data_mut(|data| data.get_temp_mut_or_insert_with(slot(), empty).clone())
}

/// Run `read` against the session installed for this frame.
///
/// The context's data lock is released before the session lock is taken; handlers inside `read`
/// may therefore use the context freely, but must not call [`with`] re-entrantly.
pub(crate) fn with<R>(ctx: &egui::Context, read: impl FnOnce(&mut PlainSession) -> R) -> R {
    let handle = handle(ctx);
    let mut session = handle.lock().unwrap_or_else(|poison| poison.into_inner());
    read(&mut session)
}

/// Point this frame's plain accessors at the active instance's session handle.
pub(crate) fn install(ctx: &egui::Context, session: SharedSession) {
    ctx.data_mut(|data| data.insert_temp(slot(), session));
}

/// Let a focused Helix editor defer a claimed `u`/`U` key instead of undoing one tab locally.
pub(crate) fn modal_history(ctx: &egui::Context, eligible: bool, chars: &[char]) -> bool {
    if !eligible {
        return false;
    }
    let undo = match chars {
        ['u'] => true,
        ['U'] => false,
        _ => return false,
    };
    with(ctx, |session| {
        let claimed = if undo { session.claims_undo } else { session.claims_redo };
        if claimed {
            session.history_request = Some(undo);
        }
        claimed
    })
}

/// Ask the active view to scroll this many rows on its next paint (`Ctrl-e` / `Ctrl-y`).
pub(crate) fn ask_scroll_rows(ctx: &egui::Context, rows: f32) {
    with(ctx, |session| session.scroll_rows = rows);
}

/// Spend the pending scroll request and return it in points for the frame's row height.
pub(crate) fn take_scroll_rows(ctx: &egui::Context, row_h: f32) -> f32 {
    let rows = with(ctx, |session| std::mem::take(&mut session.scroll_rows));
    rows * row_h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installing_replaces_the_session_the_slot_held() {
        let ctx = egui::Context::default();
        with(&ctx, |session| session.scroll_rows = 5.0);
        install(&ctx, empty());
        assert_eq!(with(&ctx, |session| session.scroll_rows), 0.0, "the installed session wins");
    }

    #[test]
    fn installing_the_same_handle_keeps_the_session_in_place() {
        let ctx = egui::Context::default();
        let shared = empty();
        install(&ctx, shared.clone());
        with(&ctx, |session| session.scroll_rows = 7.0);
        install(&ctx, shared);
        assert_eq!(with(&ctx, |session| session.scroll_rows), 7.0);
    }

    #[test]
    fn two_contexts_keep_their_sessions_apart() {
        let first = egui::Context::default();
        let second = egui::Context::default();
        with(&first, |session| session.scroll_rows = 1.0);
        with(&second, |session| session.scroll_rows = 2.0);
        assert_eq!(with(&first, |session| session.scroll_rows), 1.0);
        assert_eq!(with(&second, |session| session.scroll_rows), 2.0);
    }

    #[test]
    fn history_claims_and_requests_do_not_leak_across_tabs() {
        let ctx = egui::Context::default();
        let first = empty();
        first.lock().unwrap().claims_undo = true;
        install(&ctx, first);
        assert!(modal_history(&ctx, true, &['u']));
        assert!(!modal_history(&ctx, true, &['U']));
        assert_eq!(with(&ctx, |session| session.history_request.take()), Some(true));
        assert_eq!(with(&ctx, |session| session.history_request.take()), None);

        assert!(modal_history(&ctx, true, &['u']));
        install(&ctx, empty());
        assert!(!modal_history(&ctx, true, &['u']));
        assert_eq!(with(&ctx, |session| session.history_request.take()), None);
    }
}
