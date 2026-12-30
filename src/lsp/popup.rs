//! Lists painted above the editor: hover, completion, locations, and code actions.

use crate::i18n::t;
use serde_json::Value;
use std::path::PathBuf;

use super::features::SnippetStop;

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
    pub(crate) label_detail: String,
    pub(crate) label_description: String,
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
    /// Tab stops and mirrors of a format-2 completion, relative to `insert`.
    pub(crate) tab_stops: Vec<SnippetStop>,
    /// A completion's raw item has already been sent to `completionItem/resolve`.
    pub(crate) resolved: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct Popup {
    pub(crate) kind: PopupKind,
    pub(crate) items: Vec<PopupItem>,
    /// Every candidate returned by the server; `items` is the narrowed view.
    pub(crate) candidates: Vec<PopupItem>,
    /// The identifier prefix a completion list is being narrowed by.
    pub(crate) query: String,
    pub(crate) text: String,
    pub(crate) selected: usize,
    /// A reply-specific heading, such as References or Implementations; empty uses the kind's name.
    pub(crate) title: String,
    /// Whether a completion list was requested by typing rather than by the reader's shortcut.
    pub(crate) automatic: bool,
    /// Project file the list belongs to; completion resolution and acceptance stay within it.
    pub(crate) origin: Option<PathBuf>,
}

impl Popup {
    /// A list of locations headed by the request that produced it.
    pub(crate) fn locations(items: Vec<PopupItem>, origin: PathBuf, method: &str) -> Self {
        let title = match method {
            "textDocument/references" => t("lsp-popup-references"),
            "textDocument/implementation" => t("lsp-popup-implementations"),
            _ => String::new(),
        };
        Self {
            kind: PopupKind::Locations,
            items,
            candidates: Vec::new(),
            query: String::new(),
            text: String::new(),
            selected: 0,
            title,
            automatic: false,
            origin: Some(origin),
        }
    }

    /// A completion list, widened when the reader erases part of the typed prefix.
    pub(crate) fn completion(
        items: Vec<PopupItem>, origin: PathBuf, query: String, automatic: bool,
    ) -> Self {
        Self {
            kind: PopupKind::Completion,
            items: items.clone(),
            candidates: items,
            query,
            text: String::new(),
            selected: 0,
            title: String::new(),
            automatic,
            origin: Some(origin),
        }
    }

    /// Append typed text and keep every replacement range covering it.
    ///
    /// Returns false when nothing matches, so the caller can dismiss the list.
    pub(crate) fn type_completion(&mut self, text: &str) -> bool {
        self.shift_completion_ranges(text.len(), true);
        self.query.push_str(text);
        self.refine_completion()
    }

    /// Erase the last filter character and shrink the ranges the editor also erased.
    ///
    /// Returns false when the query was already empty or nothing matches any more.
    pub(crate) fn erase_completion(&mut self) -> bool {
        let Some(removed) = self.query.pop() else { return false };
        self.shift_completion_ranges(removed.len_utf8(), false);
        self.refine_completion()
    }

    fn shift_completion_ranges(&mut self, bytes: usize, extend: bool) {
        for item in &mut self.candidates {
            if let Some((_, end)) = &mut item.range {
                *end = if extend { end.saturating_add(bytes) } else { end.saturating_sub(bytes) };
            }
        }
    }

    fn refine_completion(&mut self) -> bool {
        let query = self.query.to_lowercase();
        self.items = self
            .candidates
            .iter()
            .filter(|item| item.label.to_lowercase().starts_with(&query))
            .cloned()
            .collect();
        self.selected = 0;
        !self.items.is_empty()
    }
}
