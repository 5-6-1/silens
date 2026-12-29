//! The document tool: versioned, verified, atomic text commits.
//!
//! Callers name the document version their offsets were computed against. Edits against the
//! current version take a direct path; older versions are mapped through the buffer's anchors,
//! which follow insertions, deletions, undo and redo alike. Every stale edit must carry the text
//! it expects at its range, and that text is checked both before and after mapping. Nothing is
//! written until every edit in the batch has passed, and the whole batch is one undo step.

use std::fmt;

use super::{Body, Doc};

/// How many recent versions stay available for mapping stale edits.
pub(crate) const TRACKED_VERSIONS: usize = 64;

/// One replacement in a [`Doc::commit`] batch. Offsets are UTF-8 byte offsets in the version the
/// caller names; `expected` is the text the caller believes occupies `from..to` at that version
/// and is mandatory when the version is not the current one.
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

/// Why a batch was refused. A refused batch changes neither the text nor the undo history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EditError {
    /// The document is read-only.
    ReadOnly,
    /// The caller named a version that is neither current nor still remembered.
    UnknownVersion(u64),
    /// A range is reversed or extends past the end of the version it addresses.
    OutOfBounds { from: usize, to: usize, len: usize },
    /// A range endpoint falls inside a UTF-8 character.
    NotCharBoundary(usize),
    /// A stale edit did not say what text it expects to replace.
    MissingContext,
    /// The expected text is not what occupies the mapped range.
    ContextMismatch { from: usize, to: usize },
    /// Two edits would replace overlapping ranges.
    Overlapping,
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReadOnly => write!(f, "the document is read-only"),
            Self::UnknownVersion(version) => {
                write!(f, "document version {version} is not available")
            }
            Self::OutOfBounds { from, to, len } => {
                write!(f, "range {from}..{to} is outside a document of length {len}")
            }
            Self::NotCharBoundary(offset) => write!(f, "offset {offset} splits a character"),
            Self::MissingContext => write!(f, "a stale edit must state its expected text"),
            Self::ContextMismatch { from, to } => {
                write!(f, "expected text no longer matches range {from}..{to}")
            }
            Self::Overlapping => write!(f, "edits overlap"),
        }
    }
}

impl std::error::Error for EditError {}

fn validate(snapshot: &text::BufferSnapshot, from: usize, to: usize) -> Result<(), EditError> {
    let len = snapshot.len();
    if from > to || to > len {
        return Err(EditError::OutOfBounds { from, to, len });
    }
    let rope = snapshot.as_rope();
    if !rope.is_char_boundary(from) {
        return Err(EditError::NotCharBoundary(from));
    }
    if !rope.is_char_boundary(to) {
        return Err(EditError::NotCharBoundary(to));
    }
    Ok(())
}

fn text_in(snapshot: &text::BufferSnapshot, from: usize, to: usize) -> String {
    snapshot.chars_for_range(from..to).collect()
}

impl Doc {
    /// The current document version; edits computed against it take the direct path.
    pub(crate) fn version(&self) -> u64 {
        self.revision
    }

    /// Apply `edits`, all of which were computed against `base_version`, as one atomic step.
    ///
    /// Returns the version the document has after the call. A batch of no-ops leaves the version
    /// unchanged. On success the caret rests at the end of the first replacement.
    pub(crate) fn commit(
        &mut self, base_version: u64, edits: &[TextEdit],
    ) -> Result<u64, EditError> {
        let current_version = self.revision;
        let mut resolved: Vec<(usize, usize, &str)> = Vec::with_capacity(edits.len());

        if base_version == current_version {
            if !matches!(&self.body, Body::Rope(_)) {
                return Err(EditError::ReadOnly);
            }
            let Body::Rope(editor) = &self.body else {
                unreachable!();
            };
            let snapshot = editor.snapshot();
            for edit in edits {
                validate(&snapshot, edit.from, edit.to)?;
                if let Some(expected) = &edit.expected
                    && text_in(&snapshot, edit.from, edit.to) != *expected
                {
                    return Err(EditError::ContextMismatch { from: edit.from, to: edit.to });
                }
                resolved.push((edit.from, edit.to, edit.new_text.as_str()));
            }
        } else {
            let Body::Rope(editor) = &self.body else {
                return Err(EditError::ReadOnly);
            };
            if base_version > current_version {
                return Err(EditError::UnknownVersion(base_version));
            }
            let Some(old) =
                self.versions.iter().find(|(version, _)| *version == base_version).map(|(_, s)| s)
            else {
                return Err(EditError::UnknownVersion(base_version));
            };
            let current = editor.snapshot();
            for edit in edits {
                let expected = edit.expected.as_deref().ok_or(EditError::MissingContext)?;
                validate(old, edit.from, edit.to)?;
                if text_in(old, edit.from, edit.to) != expected {
                    return Err(EditError::ContextMismatch { from: edit.from, to: edit.to });
                }
                // Insertions at the region's boundaries stay outside it; insertions at a point
                // range count as before that point.
                let (start_anchor, end_anchor) = if edit.from == edit.to {
                    let point = old.anchor_after(edit.from);
                    (point, point)
                } else {
                    (old.anchor_after(edit.from), old.anchor_before(edit.to))
                };
                let from = current.offset_for_anchor(&start_anchor);
                let to = current.offset_for_anchor(&end_anchor);
                if to > current.len() || from > to || text_in(&current, from, to) != expected {
                    return Err(EditError::ContextMismatch { from, to });
                }
                resolved.push((from, to, edit.new_text.as_str()));
            }
        }

        resolved.retain(|(from, to, text)| from != to || !text.is_empty());
        if resolved.is_empty() {
            return Ok(current_version);
        }
        resolved.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
        if resolved.windows(2).any(|pair| pair[0].1 > pair[1].0) {
            return Err(EditError::Overlapping);
        }
        let Body::Rope(editor) = &mut self.body else {
            return Err(EditError::ReadOnly);
        };
        editor.replace_many_alone(&resolved);
        self.touch();
        Ok(self.revision)
    }

    /// Commit edits planned against the version that is current right now.
    pub(crate) fn commit_current(&mut self, edits: &[TextEdit]) -> Result<u64, EditError> {
        let version = self.version();
        self.commit(version, edits)
    }

    /// Commit one replacement as part of the current automatic typing run, so a burst of
    /// keystrokes collapses into one undo step.
    pub(crate) fn commit_typing(&mut self, edit: TextEdit) -> Result<(), EditError> {
        self.commit_automatic(edit, super::super::editor_model::RunKind::Typing)
    }

    /// Commit one replacement as part of the current automatic deletion run.
    pub(crate) fn commit_deleting(&mut self, edit: TextEdit) -> Result<(), EditError> {
        self.commit_automatic(edit, super::super::editor_model::RunKind::Deletion)
    }

    /// Commit one structural replacement (a newline, an indent) as an automatic run of its own.
    pub(crate) fn commit_structural(&mut self, edit: TextEdit) -> Result<(), EditError> {
        self.commit_automatic(edit, super::super::editor_model::RunKind::Structural)
    }

    fn commit_automatic(
        &mut self, edit: TextEdit, kind: super::super::editor_model::RunKind,
    ) -> Result<(), EditError> {
        let Body::Rope(editor) = &mut self.body else {
            return Err(EditError::ReadOnly);
        };
        let snapshot = editor.snapshot();
        validate(&snapshot, edit.from, edit.to)?;
        if edit.from == edit.to && edit.new_text.is_empty() {
            return Ok(());
        }
        editor.replace_range_run(edit.from, edit.to, &edit.new_text, kind);
        self.touch();
        Ok(())
    }

    /// End an automatic typing or deleting run; an explicit command session stays open.
    pub(crate) fn end_automatic_run(&mut self) {
        self.break_typing();
    }

    /// Run one finite editing command so that every commit inside it is one undo step.
    ///
    /// The tool owns the grouping: callers state the command's extent and never open or close
    /// undo sessions themselves. A session already open around the call stays open, so a
    /// command nested inside a longer editing session only joins it.
    pub(crate) fn command<R>(&mut self, run: impl FnOnce(&mut Doc) -> R) -> R {
        let opened = !self.session_open();
        if opened {
            self.session(true);
        }
        let result = run(self);
        if opened {
            self.session(false);
        }
        result
    }

    /// End the current undo group and start a new one, so the next undo stops here.
    pub(crate) fn checkpoint(&mut self) {
        if let Body::Rope(editor) = &mut self.body {
            editor.session(false);
            editor.session(true);
        }
    }

    /// Open an editing session whose later commits share one undo step.
    ///
    /// For interactions that span several keys or frames, such as insert mode or a live
    /// preview. Closing it is the job of [`Doc::end_session`].
    pub(crate) fn begin_session(&mut self) {
        self.session(true);
    }

    /// Close the editing session opened by [`Doc::begin_session`].
    pub(crate) fn end_session(&mut self) {
        self.session(false);
    }
}
