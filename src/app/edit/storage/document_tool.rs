//! The document tool: the long-lived owner of every open document's editing state.
//!
//! The tool owns the tab states, and with them each tab's editor model, edit history, caret,
//! selection, dirty flag and per-file view state. The shell reaches that state through the tool;
//! configurations borrow one slot for a frame and never take ownership of it.
//!
//! Keeping the storage in a named tool makes the ownership boundary explicit: a configuration
//! cannot stash an editor for a later frame, and a frame cannot drop the state while drawing.

use std::ops::{Deref, Index, IndexMut};

use crate::{Document, TabState};

impl std::ops::Deref for crate::App {
    type Target = DocumentTool;

    fn deref(&self) -> &Self::Target {
        &self.state
    }
}

impl std::ops::DerefMut for crate::App {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.state
    }
}

/// One open tab's authoritative editing state.
#[derive(Default)]
pub(crate) struct DocumentTool {
    /// Open documents, in tab order. The tool is their only long-lived owner.
    pub(crate) tabs: Vec<Document>,
    /// Editing state for the document in the same slot.
    states: Vec<TabState>,
}

impl DocumentTool {
    /// Push one tab's state. Keeping this on the tool lets callers that still assemble
    /// `TabState` directly stay source-compatible while the tool grows its own fields.
    #[cfg(test)]
    pub(crate) fn push(&mut self, state: TabState) {
        debug_assert_eq!(self.tabs.len(), self.states.len() + 1);
        self.states.push(state);
    }

    /// How many document slots the tool holds.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.states.len()
    }

    /// Add one document and its editing state together; the two stores never drift in length.
    pub(crate) fn push_owned(&mut self, document: Document, state: TabState) -> usize {
        debug_assert_eq!(self.tabs.len(), self.states.len());
        let index = self.tabs.len();
        self.tabs.push(document);
        self.states.push(state);
        index
    }

    /// Remove one document and its editing state together.
    pub(crate) fn remove_owned(&mut self, index: usize) -> Option<(Document, TabState)> {
        debug_assert_eq!(self.tabs.len(), self.states.len());
        if index >= self.states.len() {
            return None;
        }
        let document = self.tabs.remove(index);
        let state = self.states.remove(index);
        Some((document, state))
    }

    /// Replace one document and its editing state together.
    pub(crate) fn replace_owned(&mut self, index: usize, document: Document, state: TabState) {
        debug_assert_eq!(self.tabs.len(), self.states.len());
        self.tabs[index] = document;
        self.states[index] = state;
    }

    /// Swap two documents and their editing states together.
    pub(crate) fn swap_owned(&mut self, a: usize, b: usize) {
        debug_assert_eq!(self.tabs.len(), self.states.len());
        self.tabs.swap(a, b);
        self.states.swap(a, b);
    }

    /// Drop trailing documents and their editing states together.
    pub(crate) fn truncate_owned(&mut self, len: usize) {
        debug_assert_eq!(self.tabs.len(), self.states.len());
        self.tabs.truncate(len);
        self.states.truncate(len);
    }

    /// Mutable access to one tab's state; the tool keeps control of how callers reach its storage.
    pub(crate) fn get_mut(&mut self, index: usize) -> Option<&mut TabState> {
        self.states.get_mut(index)
    }

    /// Mutable access to one tab's language session, found by its instance id. A session that
    /// is currently checked out is a placeholder and is skipped.
    pub(crate) fn lsp_session_mut(&mut self, id: u64) -> Option<&mut crate::lsp::LspSession> {
        self.states
            .iter_mut()
            .filter_map(|state| state.instance.as_mut())
            .map(|instance| &mut instance.lsp)
            .find(|session| session.id == id && !session.checked_out)
    }

    /// Mutable access to one tab's language session slot, checked out or not: the receiver for
    /// a session coming back from [`super::App::take_lsp_session`].
    pub(crate) fn lsp_session_slot_mut(&mut self, id: u64) -> Option<&mut crate::lsp::LspSession> {
        self.states
            .iter_mut()
            .filter_map(|state| state.instance.as_mut())
            .map(|instance| &mut instance.lsp)
            .find(|session| session.id == id)
    }

    /// Every tab's language session, checked-out placeholders included.
    pub(crate) fn lsp_sessions_mut(&mut self) -> impl Iterator<Item = &mut crate::lsp::LspSession> {
        self.states
            .iter_mut()
            .filter_map(|state| state.instance.as_mut())
            .map(|instance| &mut instance.lsp)
    }

    /// Borrow one document and its editing state together, never either store on its own.
    pub(crate) fn get_doc_and_state_mut(
        &mut self, index: usize,
    ) -> Option<(&mut Document, &mut TabState)> {
        let document = self.tabs.get_mut(index)?;
        let state = self.states.get_mut(index)?;
        Some((document, state))
    }

    /// Drop every slot in tests that start from an empty session.
    #[cfg(test)]
    pub(crate) fn clear(&mut self) {
        self.tabs.clear();
        self.states.clear();
    }
}

impl Deref for DocumentTool {
    type Target = [TabState];

    fn deref(&self) -> &Self::Target {
        &self.states
    }
}

impl Index<usize> for DocumentTool {
    type Output = TabState;

    fn index(&self, index: usize) -> &Self::Output {
        &self.states[index]
    }
}

impl IndexMut<usize> for DocumentTool {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.states[index]
    }
}

impl<'a> IntoIterator for &'a DocumentTool {
    type Item = &'a TabState;
    type IntoIter = std::slice::Iter<'a, TabState>;

    fn into_iter(self) -> Self::IntoIter {
        self.states.iter()
    }
}

impl<'a> IntoIterator for &'a mut DocumentTool {
    type Item = &'a mut TabState;
    type IntoIter = std::slice::IterMut<'a, TabState>;

    fn into_iter(self) -> Self::IntoIter {
        self.states.iter_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_document_tool_has_no_mutable_deref_bypass() {
        let source = include_str!("document_tool.rs");
        let production = source.split("#[cfg(test)]").next().unwrap_or("");
        assert!(!production.contains("impl DerefMut for DocumentTool"));
        assert!(!production.contains("TabSlot"));
        assert!(!production.contains("impl DerefMut for TabState"));
    }

    #[test]
    fn paired_lifecycle_mutations_keep_both_stores_in_step() {
        let mut tool = DocumentTool::default();
        for generation in [11_u64, 22, 33] {
            let mut state = TabState::default();
            state.edit.generation = generation;
            tool.push_owned(Document::untitled(), state);
        }
        assert_eq!(tool.len(), 3);

        tool.swap_owned(0, 2);
        assert_eq!(tool[0].edit.generation, 33);
        assert_eq!(tool[2].edit.generation, 11);

        let mut replacement = TabState::default();
        replacement.edit.generation = 44;
        tool.replace_owned(1, Document::untitled(), replacement);
        assert_eq!(tool[1].edit.generation, 44);

        let (_, removed) = tool.remove_owned(1).expect("the middle slot exists");
        assert_eq!(removed.edit.generation, 44);
        assert_eq!(tool.len(), 2);

        tool.truncate_owned(1);
        assert_eq!(tool.tabs.len(), 1);
        assert_eq!(tool.len(), 1);
    }

    #[test]
    fn only_the_document_tool_mutates_the_document_vector() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files = Vec::new();
        collect(&root.join("src"), &mut files);
        let mut offenders = Vec::new();
        for file in files {
            let Ok(text) = std::fs::read_to_string(&file) else { continue };
            let production = text.split("#[cfg(test)]").next().unwrap_or("");
            if production.contains(".tabs.push(")
                || production.contains(".tabs.remove(")
                || production.contains(".tabs.swap(")
                || production.contains(".tabs.truncate(")
                || production.contains(".tabs.clear(")
                || production.contains(".tabs.insert(")
                || production.contains(".tabs.retain(")
            {
                offenders.push(file);
            }
        }
        assert!(
            offenders.is_empty(),
            "documents must change only through DocumentTool: {offenders:?}"
        );

        fn collect(dir: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
            let Ok(entries) = std::fs::read_dir(dir) else { return };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    collect(&path, files);
                } else if path.extension().and_then(|e| e.to_str()) == Some("rs")
                    && !path.file_name().and_then(|n| n.to_str()).is_some_and(|name| {
                        name.ends_with("_tests.rs")
                            || matches!(name, "document_tool.rs" | "harness.rs")
                    })
                {
                    files.push(path);
                }
            }
        }
    }
}
