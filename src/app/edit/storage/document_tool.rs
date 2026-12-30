//! The document tool: the long-lived owner of every open document's editing state.
//!
//! The tool owns the tab states, and with them each tab's editor model, edit history, caret,
//! selection, dirty flag and per-file view state. The shell reaches that state through the tool;
//! configurations borrow one slot for a frame and never take ownership of it.
//!
//! Keeping the storage in a named tool makes the ownership boundary explicit: a configuration
//! cannot stash an editor for a later frame, and a frame cannot drop the state while drawing.

use std::ops::{Deref, DerefMut, Index, IndexMut};

use crate::{Document, TabState};

/// One open document's slot. The state is still the only payload here; more per-tab view
/// state moves in as the shell stops keeping it beside the document tool.
#[derive(Default)]
pub(crate) struct TabSlot {
    pub(crate) state: TabState,
}

impl Deref for TabSlot {
    type Target = TabState;

    fn deref(&self) -> &Self::Target {
        &self.state
    }
}

impl DerefMut for TabSlot {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.state
    }
}

/// One slot per open document: the authoritative editing state for the whole session.
#[derive(Default)]
pub(crate) struct DocumentTool {
    tabs: Vec<TabSlot>,
}

impl DocumentTool {
    /// Push one tab's state into a new slot. Keeping this on the tool lets callers that still
    /// assemble `TabState` directly stay source-compatible while slots gain their own fields.
    #[cfg(test)]
    pub(crate) fn push(&mut self, state: TabState) {
        self.tabs.push(TabSlot { state });
    }

    /// How many document slots the tool holds.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.tabs.len()
    }

    /// Add one tab and its editing state together; the two stores never drift in length.
    pub(crate) fn push_with(
        &mut self, documents: &mut Vec<Document>, document: Document, state: TabState,
    ) -> usize {
        debug_assert_eq!(documents.len(), self.tabs.len());
        let index = documents.len();
        documents.push(document);
        self.tabs.push(TabSlot { state });
        index
    }

    /// Remove one document and its editing state together.
    pub(crate) fn remove_with(
        &mut self, documents: &mut Vec<Document>, index: usize,
    ) -> Option<(Document, TabState)> {
        debug_assert_eq!(documents.len(), self.tabs.len());
        if index >= self.tabs.len() {
            return None;
        }
        let document = documents.remove(index);
        let slot = self.tabs.remove(index);
        Some((document, slot.state))
    }

    /// Replace one document and its editing state together.
    pub(crate) fn replace_with(
        &mut self, documents: &mut [Document], index: usize, document: Document, state: TabState,
    ) {
        debug_assert_eq!(documents.len(), self.tabs.len());
        documents[index] = document;
        self.tabs[index] = TabSlot { state };
    }

    /// Swap two documents and their editing states together.
    pub(crate) fn swap_with(&mut self, documents: &mut [Document], a: usize, b: usize) {
        debug_assert_eq!(documents.len(), self.tabs.len());
        documents.swap(a, b);
        self.tabs.swap(a, b);
    }

    /// Drop trailing documents and their editing states together.
    pub(crate) fn truncate_with(&mut self, documents: &mut Vec<Document>, len: usize) {
        debug_assert_eq!(documents.len(), self.tabs.len());
        documents.truncate(len);
        self.tabs.truncate(len);
    }

    /// Mutable access to one slot; the tool keeps control of how callers reach its storage.
    pub(crate) fn get_mut(&mut self, index: usize) -> Option<&mut TabSlot> {
        self.tabs.get_mut(index)
    }

    /// Drop every slot in tests that start from an empty session.
    #[cfg(test)]
    pub(crate) fn clear(&mut self) {
        self.tabs.clear();
    }
}

impl Deref for DocumentTool {
    type Target = Vec<TabSlot>;

    fn deref(&self) -> &Self::Target {
        &self.tabs
    }
}

impl Index<usize> for DocumentTool {
    type Output = TabSlot;

    fn index(&self, index: usize) -> &Self::Output {
        &self.tabs[index]
    }
}

impl IndexMut<usize> for DocumentTool {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.tabs[index]
    }
}

impl<'a> IntoIterator for &'a DocumentTool {
    type Item = &'a TabSlot;
    type IntoIter = std::slice::Iter<'a, TabSlot>;

    fn into_iter(self) -> Self::IntoIter {
        self.tabs.iter()
    }
}

impl<'a> IntoIterator for &'a mut DocumentTool {
    type Item = &'a mut TabSlot;
    type IntoIter = std::slice::IterMut<'a, TabSlot>;

    fn into_iter(self) -> Self::IntoIter {
        self.tabs.iter_mut()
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
    }

    #[test]
    fn paired_lifecycle_mutations_keep_both_stores_in_step() {
        let mut tool = DocumentTool::default();
        let mut documents = Vec::new();
        for generation in [11_u64, 22, 33] {
            let mut state = TabState::default();
            state.edit.generation = generation;
            tool.push_with(&mut documents, Document::untitled(), state);
        }
        assert_eq!(documents.len(), 3);
        assert_eq!(tool.len(), 3);

        tool.swap_with(&mut documents, 0, 2);
        assert_eq!(tool[0].edit.generation, 33);
        assert_eq!(tool[2].edit.generation, 11);

        let mut replacement = TabState::default();
        replacement.edit.generation = 44;
        tool.replace_with(&mut documents, 1, Document::untitled(), replacement);
        assert_eq!(tool[1].edit.generation, 44);

        let (_, removed) = tool.remove_with(&mut documents, 1).expect("the middle slot exists");
        assert_eq!(removed.edit.generation, 44);
        assert_eq!(documents.len(), 2);
        assert_eq!(tool.len(), 2);

        tool.truncate_with(&mut documents, 1);
        assert_eq!(documents.len(), 1);
        assert_eq!(tool.len(), 1);
    }
}
