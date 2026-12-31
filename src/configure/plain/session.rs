//! The plain view's per-tab session: the state its key layer keeps between frames.
//!
//! It belongs to the tab's configuration instance: the instance holds the session for its whole
//! life, and the drawing and input paths borrow it explicitly for the span they need. Two tabs
//! can never read each other's cursors, registers or mode, and a configuration switch drops the
//! session with the instance that owned it. There is no shared handle and no slot beside the egui
//! context: a caller either has the session or cannot reach this state at all.

use crate::configure::plain::keys::helix::Helix;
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
use crate::fold_op::FoldOp;

/// Language features the active editor can offer in the text's right-click menu.
#[derive(Clone, Copy, Default)]
pub(crate) struct SemanticMenu {
    pub(crate) ready: bool,
    pub(crate) has_selection: bool,
}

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

/// Let a focused Helix editor defer a claimed `u`/`U` key instead of undoing one tab locally.
pub(crate) fn modal_history(session: &mut PlainSession, eligible: bool, chars: &[char]) -> bool {
    if !eligible {
        return false;
    }
    let undo = match chars {
        ['u'] => true,
        ['U'] => false,
        _ => return false,
    };
    let claimed = if undo { session.claims_undo } else { session.claims_redo };
    if claimed {
        session.history_request = Some(undo);
    }
    claimed
}

/// Ask the active view to scroll this many rows on its next paint (`Ctrl-e` / `Ctrl-y`).
pub(crate) fn ask_scroll_rows(session: &mut PlainSession, rows: f32) {
    session.scroll_rows = rows;
}

/// Spend the pending scroll request and return it in points for the frame's row height.
pub(crate) fn take_scroll_rows(session: &mut PlainSession, row_h: f32) -> f32 {
    std::mem::take(&mut session.scroll_rows) * row_h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_claims_and_requests_do_not_leak_across_tabs() {
        let mut first = PlainSession { claims_undo: true, ..Default::default() };
        assert!(modal_history(&mut first, true, &['u']));
        assert!(!modal_history(&mut first, true, &['U']));
        assert_eq!(first.history_request.take(), Some(true));
        assert_eq!(first.history_request.take(), None);

        let mut second = PlainSession::default();
        assert!(!modal_history(&mut second, true, &['u']));
        assert_eq!(second.history_request.take(), None);
    }

    #[test]
    fn scrolling_rooms_are_spent_once() {
        let mut session = PlainSession::default();
        ask_scroll_rows(&mut session, 3.0);
        assert_eq!(take_scroll_rows(&mut session, 10.0), 30.0);
        assert_eq!(take_scroll_rows(&mut session, 10.0), 0.0);
    }
}
