//! The document tool: the long-lived owner of every open document's editing state.
//!
//! The tool owns the tab states, and with them each tab's editor model, edit history, caret,
//! selection, dirty flag and per-file view state. The shell reaches that state through the tool;
//! configurations borrow one slot for a frame and never take ownership of it.
//!
//! Keeping the storage in a named tool makes the ownership boundary explicit: a configuration
//! cannot stash an editor for a later frame, and a frame cannot drop the state while drawing.

use std::ops::{Deref, DerefMut};

use crate::TabState;

/// One slot per open document: the authoritative editing state for the whole session.
#[derive(Default)]
pub(crate) struct DocumentTool {
    tabs: Vec<TabState>,
}

impl DocumentTool {
    /// How many document slots the tool holds.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.tabs.len()
    }
}

impl Deref for DocumentTool {
    type Target = Vec<TabState>;

    fn deref(&self) -> &Self::Target {
        &self.tabs
    }
}

impl DerefMut for DocumentTool {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.tabs
    }
}

impl<'a> IntoIterator for &'a DocumentTool {
    type Item = &'a TabState;
    type IntoIter = std::slice::Iter<'a, TabState>;

    fn into_iter(self) -> Self::IntoIter {
        self.tabs.iter()
    }
}

impl<'a> IntoIterator for &'a mut DocumentTool {
    type Item = &'a mut TabState;
    type IntoIter = std::slice::IterMut<'a, TabState>;

    fn into_iter(self) -> Self::IntoIter {
        self.tabs.iter_mut()
    }
}
