//! The plain view's per-tab session: the state its key layer keeps between frames.
//!
//! It belongs to the tab's configuration instance (the plain renderer, or the Markdown page that
//! draws a plain source side) rather than to egui's shared temporary store, so two tabs can never
//! read each other's cursors, registers or mode, and a configuration switch drops them with the
//! instance. During a frame the shell installs the active tab's session in a slot beside the
//! context: every key handler and drawing helper already receives `&Context`, so they read and
//! write the installed session through [`with`]. A frame that never installs one (a bare context
//! in a unit test) keeps its session in the slot itself.
//!
//! Accessors inside [`with`] must only touch the session they are handed. The closure runs under
//! egui's data lock, so calling another `ctx.data`/`with` from inside it would try to take the
//! same lock twice.

use crate::app::edit::folds::FoldOp;
use crate::app::ui::context_menu::SemanticMenu;
use crate::configure::plain::keys::helix::{Helix, Range};
use crate::configure::plain::keys::helix_burst::Burst;
use crate::configure::plain::keys::helix_jump::Jumps;
use crate::configure::plain::keys::helix_macro::Macros;
use crate::configure::plain::keys::helix_menu::Menu;
use crate::configure::plain::keys::helix_register::Registers;
use crate::configure::plain::keys::helix_repeat::Last;
use crate::configure::plain::keys::helix_search;
use crate::configure::plain::keys::{
    helix_command, helix_label, helix_match, helix_picker, helix_select,
};

/// State the plain key layer keeps for one open tab between frames.
#[derive(Clone, Default)]
pub(crate) struct PlainSession {
    /// Cursors beyond the one the buffer owns, for the ordinary (non-hx) key table.
    pub(crate) multi: Vec<Range>,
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
    egui::Id::unique("silens/plain-session")
}

/// Run `read` against the session installed for this frame.
///
/// With nothing installed the slot itself holds a default session, so callers that never pass
/// through the shell's frame (the key-layer tests) keep working against the context they own.
pub(crate) fn with<R>(ctx: &egui::Context, read: impl FnOnce(&mut PlainSession) -> R) -> R {
    ctx.data_mut(|data| read(data.get_temp_mut_or_default::<PlainSession>(slot())))
}

/// Make `session` the state this frame's plain accessors see, replacing any previous snapshot.
pub(crate) fn install(ctx: &egui::Context, session: PlainSession) {
    ctx.data_mut(|data| data.insert_temp(slot(), session));
}

/// Take the installed session out of the slot, so it can go back to the instance that owns it.
pub(crate) fn take(ctx: &egui::Context) -> Option<PlainSession> {
    ctx.data_mut(|data| data.remove_temp::<PlainSession>(slot()))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installing_replaces_the_session_the_slot_held() {
        let ctx = egui::Context::default();
        with(&ctx, |session| session.multi.push(Range::point(1)));
        install(&ctx, PlainSession::default());
        assert!(with(&ctx, |session| session.multi.is_empty()), "the installed session wins");
    }

    #[test]
    fn taking_removes_the_session_from_the_slot() {
        let ctx = egui::Context::default();
        let mut session = PlainSession::default();
        session.multi.push(Range::point(7));
        install(&ctx, session);
        let taken = take(&ctx).expect("an installed session can be taken back");
        assert_eq!(taken.multi.len(), 1);
        assert!(take(&ctx).is_none(), "a taken session is no longer in the slot");
    }

    #[test]
    fn two_contexts_keep_their_sessions_apart() {
        let first = egui::Context::default();
        let second = egui::Context::default();
        with(&first, |session| session.multi.push(Range::point(1)));
        with(&second, |session| session.multi.push(Range::point(2)));
        assert_eq!(with(&first, |session| session.multi[0].from()), 1);
        assert_eq!(with(&second, |session| session.multi[0].from()), 2);
    }

    #[test]
    fn history_claims_and_requests_do_not_leak_across_tabs() {
        let ctx = egui::Context::default();
        install(&ctx, PlainSession { claims_undo: true, ..PlainSession::default() });
        assert!(modal_history(&ctx, true, &['u']));
        assert!(!modal_history(&ctx, true, &['U']));
        assert_eq!(with(&ctx, |session| session.history_request.take()), Some(true));
        assert_eq!(with(&ctx, |session| session.history_request.take()), None);

        assert!(modal_history(&ctx, true, &['u']));
        install(&ctx, PlainSession::default());
        assert!(!modal_history(&ctx, true, &['u']));
        assert_eq!(with(&ctx, |session| session.history_request.take()), None);
    }
}
