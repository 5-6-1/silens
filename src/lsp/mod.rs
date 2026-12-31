//! Optional external language services. Nothing here starts until the reader enables it.

mod client;
mod completion;
mod config;
mod documents;
mod edit;
mod events;
mod events_actions;
mod features;
mod formatting;
mod host;
mod host_typing;
pub(crate) mod hover;
mod lifecycle;
pub(crate) mod markup;
mod paint;
mod popup;
mod query;
mod rename;
mod semantic;
mod signature;
mod snippet;
mod snippet_keys;
mod sync;
mod transport;
pub(crate) mod ui;
pub(crate) mod workspace_edit;

#[cfg(test)]
use client::DocumentSync;
use client::{Client, Status};
use config::Config;
pub(crate) use documents::Diagnostic;
pub(crate) use features::InlayHint as LspInlayHint;
use features::InlayHint;
pub(crate) use popup::{Popup, PopupItem, PopupKind};
pub(crate) use query::{StatusTone, active_snapshot, status_view};
pub(crate) use semantic::apply as apply_semantic;
#[cfg(test)]
pub(crate) use semantic::test_overlay;
pub(crate) use semantic::{SemanticRole, SharedOverlay as SemanticOverlay};
use signature::SignatureHelp;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const DEBOUNCE: Duration = Duration::from_millis(150);
const DOC_LIMIT: usize = 4 * 1024 * 1024;
const DIAGNOSTIC_LIMIT: usize = 2_000;

#[derive(Clone, Debug)]
pub(crate) struct Notice {
    pub(crate) text: String,
    pub(crate) error: bool,
    pub(crate) at: Instant,
}

#[derive(Clone, Debug)]
pub(crate) struct StartFailure {
    pub(crate) root: PathBuf,
    pub(crate) language: String,
    pub(crate) command: String,
    pub(crate) message: String,
}

/// A document as the language layer sees it. Built only for editable, local, in-memory text.
pub(crate) struct Snapshot {
    pub(crate) root: PathBuf,
    pub(crate) language: String,
    pub(crate) command: String,
}

/// What a floating language list last revealed, so a reopened list or moved selection scrolls to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ListView {
    pub(crate) kind: u8,
    pub(crate) items: usize,
    pub(crate) selected: usize,
}

#[derive(Debug)]
pub(crate) struct LspHost {
    pub(crate) config: Config,
    pub(crate) clients: Vec<Client>,
    /// Paths held open by configuration instances; a document is synced only while leased.
    pub(crate) leases: BTreeMap<PathBuf, usize>,
    pub(crate) diagnostics: BTreeMap<PathBuf, Vec<Diagnostic>>,
    pub(crate) signature: Option<SignatureHelp>,
    /// The document text hash and caret position of the last automatic signature request.
    pub(crate) signature_at: Option<(PathBuf, u64, usize)>,
    /// The last document, text hash and caret the signature popup followed. Moving the caret
    /// without editing leaves another call behind, so that popup must close.
    pub(crate) signature_caret: Option<(PathBuf, u64, usize)>,
    pub(crate) inlay: BTreeMap<PathBuf, Vec<InlayHint>>,
    pub(crate) inlay_at: BTreeMap<PathBuf, u64>,
    pub(crate) on_type_at: BTreeMap<PathBuf, u64>,
    /// Validated semantic tokens for the exact text last accepted from the server.
    pub(crate) semantic: BTreeMap<PathBuf, SemanticOverlay>,
    /// Confirmed workspace edits, newest last. Undo and redo move a whole batch across tabs and files.
    pub(crate) workspace_undo: Vec<workspace_edit::AppliedEdit>,
    pub(crate) workspace_redo: Vec<workspace_edit::AppliedEdit>,
    /// Set while a workspace batch itself is moving, so its dirty updates keep the paired stack.
    pub(crate) history_replaying: bool,
    /// The live multi-cursor rename: one occurrence per cursor until Enter or Escape.
    pub(crate) rename: Option<rename::RenameSession>,
    /// An accepted format-2 completion whose placeholders are still being filled in.
    pub(crate) snippet: Option<snippet::SnippetSession>,
    pub(crate) popup: Option<Popup>,
    /// The content the reused popup area was last measured for.
    pub(crate) popup_footprint: ui::PopupFootprint,
    /// The list view whose selection was last revealed in the floating popup.
    pub(crate) popup_list: Option<ListView>,
    /// The only completion reply still allowed to replace the list.
    pub(crate) completion_request: Option<completion::CompletionRequest>,
    /// Last edited revision seen by automatic completion, with its pending trigger.
    pub(crate) completion_typing: Option<completion::CompletionTyping>,
    pub(crate) notice: Option<Notice>,
    /// Bottom edge of the active text caret in screen coordinates, published by the viewer.
    pub(crate) anchor: Option<egui::Pos2>,
    /// Word under the pointer this frame, published by the viewer for the next tick.
    pub(crate) pointer_hover: Option<hover::PointerHover>,
    /// The word whose hover card came from resting the pointer, and where the pointer was.
    pub(crate) hover_active: Option<hover::HoverKey>,
    pub(crate) hover_anchor: Option<egui::Pos2>,
    /// Screen rectangle of the hover card painted last frame. The pointer may cross from the
    /// word into this rectangle without closing the card.
    pub(crate) hover_card: Option<egui::Rect>,
    /// When the pointer first left the word or card; the card lingers briefly so the pointer
    /// can finish the trip into it.
    hover_left: Option<Instant>,
    /// A new hover starts at the top of its documentation instead of keeping the last scroll.
    pub(crate) hover_scroll_fresh: bool,
    hover_track: Option<hover::HoverTrack>,
    pub(crate) panel_open: bool,
    /// The default configuration popup's LSP settings sheet and its transient draft.
    pub(crate) sheet_open: bool,
    pub(crate) sheet_rect: egui::Rect,
    pub(crate) command_draft: String,
    pub(crate) command_language: Option<String>,
    pub(crate) failed_starts: Vec<StartFailure>,
    /// Servers the reader stopped on purpose. The frame driver must not start them again.
    pub(crate) stopped: Vec<(PathBuf, String)>,
    pub(crate) log: Vec<String>,
}

impl Default for LspHost {
    fn default() -> Self {
        Self::load()
    }
}

impl LspHost {
    fn load() -> Self {
        Self {
            config: if cfg!(test) { Config::default() } else { Config::load() },
            clients: Vec::new(),
            leases: BTreeMap::new(),
            diagnostics: BTreeMap::new(),
            signature: None,
            signature_at: None,
            signature_caret: None,
            inlay: BTreeMap::new(),
            inlay_at: BTreeMap::new(),
            on_type_at: BTreeMap::new(),
            semantic: BTreeMap::new(),
            workspace_undo: Vec::new(),
            workspace_redo: Vec::new(),
            history_replaying: false,
            rename: None,
            snippet: None,
            popup: None,
            popup_footprint: ui::PopupFootprint::default(),
            popup_list: None,
            completion_request: None,
            completion_typing: None,
            notice: None,
            anchor: None,
            pointer_hover: None,
            hover_active: None,
            hover_anchor: None,
            hover_card: None,
            hover_left: None,
            hover_scroll_fresh: false,
            hover_track: None,
            panel_open: false,
            sheet_open: false,
            sheet_rect: egui::Rect::NOTHING,
            command_draft: String::new(),
            command_language: None,
            failed_starts: Vec::new(),
            stopped: Vec::new(),
            log: Vec::new(),
        }
    }

    pub(crate) fn say(&mut self, text: impl Into<String>, error: bool) {
        self.notice = Some(Notice { text: text.into(), error, at: Instant::now() });
    }

    pub(crate) fn status_for(&self, path: &Path) -> Option<&Client> {
        let root = config::project_root(path);
        let language = config::language_of(path)?;
        self.clients.iter().find(|client| client.root == root && client.language == language)
    }

    /// Semantic colour for the active file, or nothing while the reader has it switched off.
    pub(crate) fn semantic_for(&self, path: Option<&Path>) -> Option<SemanticOverlay> {
        if !self.config.semantic_colors {
            return None;
        }
        path.and_then(|path| self.semantic.get(path)).cloned()
    }

    pub(crate) fn counts(&self, path: &Path) -> (usize, usize) {
        self.diagnostics.get(path).map_or((0, 0), |list| {
            let errors = list.iter().filter(|d| d.is_error()).count();
            let warnings = list.iter().filter(|d| d.is_warning()).count();
            (errors, warnings)
        })
    }

    pub(crate) fn is_stopped(&self, root: &Path, language: &str) -> bool {
        self.stopped.iter().any(|(stopped, lang)| stopped == root && lang == language)
    }

    /// Whether the frame driver should start this server without being asked. A stopped server
    /// waits for the reader to press Start again.
    pub(crate) fn auto_start_allowed(&self, root: &Path, language: &str, command: &str) -> bool {
        self.config.enabled
            && self.config.is_approved(root, language, command)
            && !self.is_stopped(root, language)
            && !self
                .clients
                .iter()
                .any(|c| c.root == root && c.language == language && c.command == command)
            && !self
                .failed_starts
                .iter()
                .any(|f| f.root == root && f.language == language && f.command == command)
    }
}

/// Per-frame driver: reap events, keep document versions in step, expire old requests.
pub(crate) fn tick(app: &mut crate::App, ctx: &egui::Context, click: Option<usize>) {
    app.lsp.anchor = None;
    crate::lsp::ui::poll_pointer(app, ctx, click);
    let mut host = std::mem::take(&mut app.lsp);
    let pointer = ctx.input(|input| input.pointer.hover_pos());
    host.tick_inner(app, pointer, Instant::now());
    if host.hover_waiting() {
        ctx.request_repaint_after(Duration::from_millis(60));
    }
    if host.tick_is_urgent() {
        ctx.request_repaint_after(Duration::from_millis(80));
    } else if host.clients.iter().any(|c| c.status != Status::Failed) {
        // A ready server still speaks on its own: diagnostics arrive some time after the
        // change that caused them, with no request left to wait on. Without a slow poll the
        // next keystroke would be the only thing that drains them, so a file opened and left
        // alone would never show its errors.
        ctx.request_repaint_after(Duration::from_millis(200));
    }
    app.lsp = host;
}

impl LspHost {
    /// Whether the language service owns completion for `path`.
    ///
    /// Ownership starts with the global switch and a configured command for the file's language,
    /// not when a list or a ready server happens to exist. A server that is still starting,
    /// indexing, awaiting approval, stopped or failed therefore keeps the local word list out:
    /// turning the service off, or using a language without a configured command, is what
    /// brings the local list back.
    pub(crate) fn owns_completion(&self, path: Option<&Path>) -> bool {
        if !self.config.enabled {
            return false;
        }
        let Some(language) = path.and_then(config::language_of) else { return false };
        self.config.command(language).is_some()
    }

    fn tick_is_urgent(&self) -> bool {
        self.clients.iter().any(|c| {
            matches!(c.status, Status::Starting | Status::Indexing)
                || !c.pending.is_empty()
                || c.docs.values().any(|d| !d.clean)
        }) || self.notice.is_some()
    }

    fn tick_inner(&mut self, app: &mut crate::App, pointer: Option<egui::Pos2>, now: Instant) {
        // An enabled service starts only for a project the reader already approved. Merely
        // opening a folder never grants that approval.
        if self.config.enabled
            && let Some(found) = active_snapshot(app)
            && self.auto_start_allowed(&found.root, &found.language, &found.command)
        {
            self.start(&found.root, &found.language, &found.command);
        }
        let mut index = 0;
        while index < self.clients.len() {
            let mut closed = false;
            while let Ok(event) = self.clients[index].transport.rx.try_recv() {
                if self.handle_event(index, event, app) {
                    closed = true;
                    break;
                }
            }
            if closed {
                index += 1;
                continue;
            }
            self.expire(index);
            let stale = self.sync_documents(index, app);
            for path in stale {
                self.diagnostics.remove(&path);
                self.semantic.remove(&path);
            }
            if self.release_idle_client(index) {
                continue;
            }
            index += 1;
        }
        if let Some(notice) = &self.notice
            && notice.at.elapsed() > Duration::from_secs(8)
        {
            self.notice = None;
        }
        self.refresh_inlay(app);
        self.on_type(app);
        self.refresh_signature(app);
        completion::refresh(self, app);
        self.pointer_hover(app, pointer, now);
    }
}

#[cfg(test)]
#[path = "lsp_tests.rs"]
mod tests;
