//! Optional external language services. Nothing here starts until the reader enables it.

mod client;
mod config;
mod documents;
mod edit;
mod events;
mod events_actions;
mod features;
mod host;
mod host_typing;
pub(crate) mod hover;
mod lifecycle;
pub(crate) mod markup;
mod query;
mod rename;
mod transport;
pub(crate) mod ui;
mod workspace_edit;

use client::{Client, DocumentSync, Status};
use config::Config;
pub(crate) use documents::Diagnostic;
pub(crate) use features::InlayHint as LspInlayHint;
use features::{InlayHint, SignatureHelp};
pub(crate) use query::{StatusTone, active_snapshot, status_view};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use workspace_edit::EditPlan;

const DEBOUNCE: Duration = Duration::from_millis(150);
const DOC_LIMIT: usize = 4 * 1024 * 1024;
const DIAGNOSTIC_LIMIT: usize = 2_000;

#[derive(Clone, Debug)]
pub(crate) enum PopupKind {
    Hover,
    Completion,
    Locations,
    Actions,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct PopupItem {
    pub(crate) label: String,
    pub(crate) detail: String,
    pub(crate) insert: String,
    pub(crate) target: Option<(PathBuf, usize, usize)>,
    pub(crate) edit: Option<Value>,
    /// A code action the server resolves lazily before it carries an edit.
    pub(crate) resolve: Option<Value>,
    /// A command to execute when the action has no edit of its own.
    pub(crate) command: Option<Value>,
    /// A completion's replacement range in byte offsets, when the server supplied one.
    pub(crate) range: Option<(usize, usize)>,
    pub(crate) documentation: String,
    pub(crate) additional_edits: Vec<Value>,
    pub(crate) selection: Option<(usize, usize)>,
    /// A completion's raw item has already been sent to `completionItem/resolve`.
    pub(crate) resolved: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct Popup {
    pub(crate) kind: PopupKind,
    pub(crate) items: Vec<PopupItem>,
    pub(crate) text: String,
    pub(crate) selected: usize,
    /// Project file the list belongs to; completion resolution and acceptance stay within it.
    pub(crate) origin: Option<PathBuf>,
}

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

#[derive(Debug)]
pub(crate) struct LspHost {
    pub(crate) config: Config,
    pub(crate) clients: Vec<Client>,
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
    /// A validated rename or code-action edit waiting for the reader's confirmation.
    pub(crate) pending_edit: Option<EditPlan>,
    pub(crate) pending_title: String,
    /// The live multi-cursor rename: one occurrence per cursor until Enter or Escape.
    pub(crate) rename: Option<rename::RenameSession>,
    pub(crate) popup: Option<Popup>,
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
            diagnostics: BTreeMap::new(),
            signature: None,
            signature_at: None,
            signature_caret: None,
            inlay: BTreeMap::new(),
            inlay_at: BTreeMap::new(),
            on_type_at: BTreeMap::new(),
            pending_edit: None,
            pending_title: String::new(),
            rename: None,
            popup: None,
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
pub(crate) fn tick(app: &mut crate::App, ctx: &egui::Context) {
    app.lsp.anchor = None;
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
            self.sync_documents(index, app);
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
        self.pointer_hover(app, pointer, now);
    }

    /// Open new documents and send debounced full-text changes. Versions only ever increase.
    fn sync_documents(&mut self, client_index: usize, app: &crate::App) {
        if !self.clients[client_index].initialized {
            return;
        }
        let client = &mut self.clients[client_index];
        let mut seen = Vec::new();
        for tab in 0..app.tabs.len() {
            let Some(path) = app.file_path_of(tab) else { continue };
            if config::language_of(path.as_path()) != Some(client.language.as_str()) {
                continue;
            }
            if config::project_root(&path) != client.root {
                continue;
            }
            let Some(text) = query::text_of(app, tab) else { continue };
            seen.push(path.clone());
            let hash = query::hash_text(&text);
            let uri = client::uri(&path);
            match client.docs.get_mut(&path) {
                None => {
                    client.notify(
                        "textDocument/didOpen",
                        serde_json::json!({"textDocument": {
                            "uri": uri, "languageId": client.language, "version": 1, "text": text
                        }}),
                    );
                    client.docs.insert(
                        path,
                        DocumentSync { version: 1, hash, clean: true, last_change: Instant::now() },
                    );
                }
                Some(sync) if sync.hash != hash => {
                    sync.hash = hash;
                    sync.clean = false;
                    sync.last_change = Instant::now();
                }
                Some(sync) if !sync.clean && sync.last_change.elapsed() >= DEBOUNCE => {
                    sync.version += 1;
                    sync.clean = true;
                    let version = sync.version;
                    client.notify(
                        "textDocument/didChange",
                        serde_json::json!({"textDocument": {"uri": uri, "version": version}, "contentChanges": [{"text": text}]}),
                    );
                }
                Some(_) => {}
            }
        }
        let gone: Vec<PathBuf> =
            client.docs.keys().filter(|path| !seen.contains(path)).cloned().collect();
        for path in gone {
            client.docs.remove(&path);
            client.notify(
                "textDocument/didClose",
                serde_json::json!({"textDocument": {"uri": client::uri(&path)}}),
            );
            self.diagnostics.remove(&path);
        }
    }
}

#[cfg(test)]
#[path = "lsp_tests.rs"]
mod tests;
