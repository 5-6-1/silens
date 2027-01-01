//! The language interaction state one configuration instance owns while its file is leased.

use super::completion;
use super::hover;
use super::rename;
use super::signature::SignatureHelp;
use super::snippet;
use super::{ListView, Popup};
use crate::view::lsp_windows::PopupFootprint;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// The language state one configuration instance owns while its file is leased.
///
/// Everything here follows the tab: switching away hides it with that tab's frame, and
/// releasing the instance drops it. Replies addressed to `id` after that are discarded.
#[derive(Debug)]
pub(crate) struct LspSession {
    pub(crate) id: u64,
    /// The path whose document lease keeps the servers synced; set when the session opens.
    pub(crate) lease: Option<PathBuf>,
    /// Set while the session is temporarily moved out of its tab for a handler.
    pub(crate) checked_out: bool,
    pub(crate) signature: Option<SignatureHelp>,
    /// The document text hash and caret position of the last automatic signature request.
    pub(crate) signature_at: Option<(PathBuf, u64, usize)>,
    /// The last document, text hash and caret the signature popup followed. Moving the caret
    /// without editing leaves another call behind, so that popup must close.
    pub(crate) signature_caret: Option<(PathBuf, u64, usize)>,
    /// The live multi-cursor rename: one occurrence per cursor until Enter or Escape.
    pub(crate) rename: Option<rename::RenameSession>,
    /// An accepted format-2 completion whose placeholders are still being filled in.
    pub(crate) snippet: Option<snippet::SnippetSession>,
    pub(crate) popup: Option<Popup>,
    /// The content the reused popup area was last measured for.
    pub(crate) popup_footprint: PopupFootprint,
    /// The list view whose selection was last revealed in the floating popup.
    pub(crate) popup_list: Option<ListView>,
    /// The only completion reply still allowed to replace the list.
    pub(crate) completion_request: Option<completion::CompletionRequest>,
    /// Last edited revision seen by automatic completion, with its pending trigger.
    pub(crate) completion_typing: Option<completion::CompletionTyping>,
    /// The word whose hover card came from resting the pointer, and where the pointer was.
    pub(crate) hover_active: Option<hover::HoverKey>,
    pub(crate) hover_anchor: Option<egui::Pos2>,
    /// Screen rectangle of the hover card painted last frame. The pointer may cross from the
    /// word into this rectangle without closing the card.
    pub(crate) hover_card: Option<egui::Rect>,
    /// When the pointer first left the word or card; the card lingers briefly so the pointer
    /// can finish the trip into it.
    pub(crate) hover_left: Option<Instant>,
    /// A new hover starts at the top of its documentation instead of keeping the last scroll.
    pub(crate) hover_scroll_fresh: bool,
    pub(crate) hover_track: Option<hover::HoverTrack>,
}

impl LspSession {
    /// Drop the interaction state that referred to one document after its lease or server ended.
    pub(crate) fn forget_path(&mut self, path: &Path) {
        if self.completion_request.as_ref().is_some_and(|request| request.is_for(path)) {
            self.completion_request = None;
        }
        if self.completion_typing.as_ref().is_some_and(|typing| typing.is_for(path)) {
            self.completion_typing = None;
        }
        if self.popup.as_ref().is_some_and(|popup| popup.origin.as_deref() == Some(path)) {
            self.popup = None;
            self.popup_list = None;
        }
        if self.rename.as_ref().is_some_and(|rename| rename.path == path) {
            self.rename = None;
        }
        if self.snippet.as_ref().is_some_and(|snippet| snippet.is_for(path)) {
            self.snippet = None;
        }
        let stale_signature = self.signature_at.as_ref().is_some_and(|(at, _, _)| at == path)
            || self.signature_caret.as_ref().is_some_and(|(at, _, _)| at == path);
        if stale_signature {
            self.signature = None;
            self.signature_at = None;
            self.signature_caret = None;
        }
        if self.hover_active.as_ref().is_some_and(|hover| hover.path == path) {
            self.hover_active = None;
            self.hover_card = None;
            self.hover_left = None;
            self.hover_track = None;
        }
    }

    /// Drop every piece of interaction state while keeping the session's identity and lease.
    pub(crate) fn forget_interaction(&mut self) {
        let id = self.id;
        let lease = self.lease.take();
        let checked_out = self.checked_out;
        *self = Self { id, lease, checked_out, ..Self::default() };
    }
}

impl Default for LspSession {
    /// A vacant session: id zero, never stored in a tab.
    fn default() -> Self {
        Self {
            id: 0,
            lease: None,
            checked_out: false,
            signature: None,
            signature_at: None,
            signature_caret: None,
            rename: None,
            snippet: None,
            popup: None,
            popup_footprint: PopupFootprint::default(),
            popup_list: None,
            completion_request: None,
            completion_typing: None,
            hover_active: None,
            hover_anchor: None,
            hover_card: None,
            hover_left: None,
            hover_scroll_fresh: false,
            hover_track: None,
        }
    }
}
