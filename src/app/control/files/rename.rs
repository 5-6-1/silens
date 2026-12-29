//! What a rename does to the configuration a tab is shown in.
//!
//! A name is not a request to change the page. Renaming a note from `未命名` to `未命名.md` used to
//! re-resolve the suffix, so the picker said Markdown while the page still showed 默认 until the
//! next repaint rebuilt it — and a note typed in one configuration came back in another. The rule
//! here is the reader's: the configuration the tab is shown in survives the rename, and only when
//! the new suffix cannot be shown by a configuration of the same name does the tab fall back to
//! what the new name asks for.

use crate::configure::configure;
use crate::*;

/// Move `old` to `target` without ever replacing something that is already there.
///
/// `std::fs::rename` replaces the destination on Windows and Unix; a rename is an edit of one
/// name, never permission to destroy another file. Linking first makes creation exclusive, and
/// the old name is removed only after the new one exists. A case-only rename resolves to the same
/// file and is still an ordinary rename.
pub(crate) fn move_without_overwrite(
    old: &std::path::Path, target: &std::path::Path,
) -> std::io::Result<()> {
    if target.exists() {
        let same = std::fs::canonicalize(old).ok() == std::fs::canonicalize(target).ok();
        if !same {
            return Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists));
        }
        return std::fs::rename(old, target);
    }
    std::fs::hard_link(old, target)?;
    if let Err(error) = std::fs::remove_file(old) {
        let _ = std::fs::remove_file(target);
        return Err(error);
    }
    Ok(())
}

impl App {
    /// Keep the configuration a tab is shown in across a rename.
    ///
    /// `before` is the tab's suffix before the name changed and `shown` the configuration it was
    /// drawn in; both are read by the caller while they are still true. The tab's stored choice
    /// is what the picker and the page read, so writing it here is what stops a rename from
    /// silently re-resolving the suffix — and what keeps the picker and the page agreeing.
    pub(crate) fn keep_config(&mut self, index: usize, before: Option<String>, shown: usize) {
        let after = self.suffix_of(index);
        let kept = kept(shown, before.as_deref(), after.as_deref());
        if let Some(state) = self.state.get_mut(index) {
            // One configuration per tab: the view column is only read for older sessions.
            state.file.view_config = None;
            state.file.edit_config = kept;
        }
        self.release_instance(index);
    }
}

/// The configuration one tab keeps after being renamed from `before` to `after`.
///
/// `shown` is what the tab is drawn in right now. The suffix decides whether that is still the
/// answer: unchanged means the same configuration; a changed one means the configuration of the
/// same name that admits the new suffix; and when there is none, `None` — the new name is
/// answered the way an opened file is, instead of forcing a configuration that does not apply.
pub(crate) fn kept(shown: usize, before: Option<&str>, after: Option<&str>) -> Option<usize> {
    if before == after {
        return Some(shown);
    }
    let name = configure(shown).name();
    CONFIGURES.iter().position(|configure| configure.name() == name && configure.admits(after))
}

#[cfg(test)]
#[path = "rename_tests.rs"]
mod rename_tests;
