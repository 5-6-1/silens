//! One replacement in a document commit, shared by the tool and every caller that builds batches.

/// One replacement in a [`crate::app::doc::Doc::commit`] batch. Offsets are UTF-8 byte offsets in
/// the version the caller names; `expected` is the text the caller believes occupies `from..to`
/// at that version and is mandatory when the version is not the current one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TextEdit {
    pub from: usize,
    pub to: usize,
    pub new_text: String,
    pub expected: Option<String>,
}

impl TextEdit {
    /// An unverified replacement, valid only against the current version.
    pub(crate) fn new(from: usize, to: usize, new_text: impl Into<String>) -> Self {
        Self { from, to, new_text: new_text.into(), expected: None }
    }

    /// A replacement that states which text it expects to replace.
    #[allow(dead_code)] // Callers migrating to stale-version edits use this; tests cover it now.
    pub(crate) fn verified(
        from: usize, to: usize, new_text: impl Into<String>, expected: impl Into<String>,
    ) -> Self {
        Self { from, to, new_text: new_text.into(), expected: Some(expected.into()) }
    }
}
