//! Opening, saving, and renaming documents.

use crate::configure::Aspect;
use std::path::PathBuf;

/// Above this, the whole-file read waits for the reader to press a key.
///
/// A 1 GB file takes about a second to read and another to become a rope; paying that unasked,
/// right after opening, is what made opening feel slower than the mapping alone. Under this size
/// the wait is short enough to hide behind a glance, so it still loads on its own.
pub(crate) const EAGER_BYTES: u64 = 256 * 1024 * 1024;

use crate::{
    App, CONFIGURES, Data, Document, Kind, MAX_EDIT_BYTES, Mode, Sidebar, Source, TabState,
    WINDOW_BYTES, text_hash,
};

impl App {
    /// A `file://` link was clicked: open it as a tab, or say why it cannot be.
    pub(crate) fn follow_file_link(&mut self, path: &std::path::Path) {
        if path.exists() {
            self.open(path.to_path_buf());
        } else {
            self.notice_info(format!("链接指向的文件不存在：{}", path.display()));
        }
    }

    pub(crate) fn open(&mut self, path: PathBuf) {
        // A Windows shortcut opens as the thing it points at: a reader who double-clicks a
        // shortcut to a folder expects the folder, not a refusal to read a binary file.
        let path = if super::shortcut::is_shortcut(&path) {
            match super::shortcut::resolve(&path) {
                Some(target) if target.exists() => target,
                Some(target) => {
                    self.notice_info(format!("快捷方式指向的位置不存在：{}", target.display()));
                    return;
                }
                None => {
                    self.notice_info(format!("读不出这个快捷方式指向哪里：{}", path.display()));
                    return;
                }
            }
        } else {
            path
        };
        // A binary file is not a document with a strange encoding: say so, instead of opening a
        // window of replacement characters and letting the reader work it out. Only the head is
        // read — reading the whole file here cost about a second per gigabyte, on every open,
        // before anything was mapped.
        if let Some(head) = read_head(&path)
            && crate::encoding::decode(&head).binary
        {
            self.notice_info(format!(
                "{} 看起来是二进制文件（不是文本），不打开。",
                path.display()
            ));
            return;
        }
        // A file already open switches to its tab: a second view of the same file is two caret
        // positions and two undo histories for one buffer, and the reader asked for neither.
        if let Some(index) = self
            .tabs
            .iter()
            .position(|doc| matches!(doc.source(), Source::Direct(open) if open == &path))
        {
            self.active = index;
            self.mode = Mode::Edit;
            self.render = None;
            return;
        }
        // A folder becomes the sidebar root instead of a page-sized list tab.
        if path.is_dir() {
            self.sidebar = Some(Sidebar::new(path.clone()));
            self.sidebar_open = true;
            self.settings.last_path = Some(path);
            self.persist();
            self.notice_info("已打开文件夹");
            return;
        }

        match Document::open(&path) {
            Ok(mut doc) => {
                // Resolve the configuration from the suffix before touching the
                // bytes: binary formats (PDF, images) must not be decoded as text.
                let suffix = path.extension().map(|ext| ext.to_string_lossy().to_ascii_lowercase());
                let config_index = crate::app::startup::resolve_config(
                    suffix.as_deref(),
                    doc.size(),
                    &self.settings.config_for,
                );

                let loads_text = CONFIGURES[config_index].loads_text();
                let loaded = if doc.kind() == Kind::Container {
                    doc.load_container()
                } else if loads_text {
                    doc.load_text_window(0, first_window_bytes())
                } else {
                    // Nothing to read: the renderer works from the file itself.
                    if let Data::Text(text) = doc.data_mut() {
                        text.eof = true;
                    }
                    Ok(())
                };
                match loaded {
                    Ok(()) => {
                        let huge = doc.size() > MAX_EDIT_BYTES as u64;
                        crate::timing("file loaded");
                        self.tabs.push(doc);
                        self.state.push(TabState::default());
                        self.active = self.tabs.len() - 1;
                        // A file opens on the side its configuration belongs to: text in
                        // the editor, a presentation rendered.
                        // A file opens on the edit side whenever the format has one -
                        // that is the rule - and each side resolves its own
                        // configuration from there.
                        let suffix = self.active_suffix();
                        let has_editor = CONFIGURES.iter().any(|configure| {
                            (configure.admits(suffix.as_deref()) || configure.any_suffix())
                                && configure.aspect() == Aspect::Edit
                                && configure.loads_text()
                        });
                        self.mode = if has_editor { Mode::Edit } else { Mode::View };
                        // The one runtime switch records the decision `resolve_config` made.
                        self.switch_config(config_index);
                        // A big file opens read-only so the window appears at once; the read runs
                        // *after* the first paint (`pending_load`), because a thread chewing
                        // through 150 MB during that paint made opening feel slower than before.
                        if self.tabs[self.active].size() >= crate::READ_ONLY_BYTES
                            && self.settings.auto_load_large
                        {
                            self.pending_load = Some(std::time::Instant::now());
                            if self.tabs[self.active].size() > EAGER_BYTES {
                                self.notice_info(
                                    "只读打开：按任意键整篇载入，或从「视图」里关掉自动载入",
                                );
                            }
                        }
                        self.ensure_side();
                        self.force_mode();
                        self.last_active = Some(self.active);
                        let generation = self.next_gen;
                        self.next_gen += 1;
                        let baseline = match self.tabs[self.active].data() {
                            Data::Text(text) => text_hash(&text.text),
                            _ => 0,
                        };
                        if let Some(state) = self.state.get_mut(self.active) {
                            // A read-only tab keeps the file mapped: the status bar can then report
                            // the real line count without the rope holding the bytes.
                            if CONFIGURES[config_index].read_only()
                                && let Ok(mapped) = crate::app::mapped::Mapped::open(&path)
                            {
                                crate::timing(&format!("mapped: {} lines", mapped.line_count()));
                                state.file.mapped = Some(std::sync::Arc::new(mapped));
                            }
                            // Recorded through the one switch, never written here: a second writer
                            // is how a tab ends up on a configuration nobody chose.
                            state.edit.generation = generation;
                            let (len, crlf) = match self.tabs[self.active].data() {
                                Data::Text(text) => (text.text.len(), text.crlf),
                                _ => (0, false),
                            };
                            state.edit.saved = crate::Snapshot { hash: baseline, len, crlf };
                            state.view.edit_pending = true;
                            state.view.render_pending = true;
                            let stamp = std::fs::metadata(&path).ok();
                            state.file.mtime = stamp.as_ref().and_then(|meta| meta.modified().ok());
                            state.file.disk_len = stamp.as_ref().map_or(0, std::fs::Metadata::len);
                            state.view.caret_placed = false;
                        }
                        // The rule: a file opens on the edit side whenever the
                        // format has an editor; only a huge file starts rendered.
                        self.mode = if huge { Mode::View } else { Mode::Edit };
                        self.ensure_side();
                        self.force_mode();
                        self.render = None;
                        self.focus_editor = !huge;
                        self.settings.last_path = Some(path.clone());
                        // Back where the reader left off. Set last, because choosing the
                        // configuration rebuilds the tab and would wipe the request.
                        self.land_where_left(self.active);
                        // `persist` also records the session, so the tab comes back.
                        self.persist();
                    }
                    Err(error) => self.notice_error(format!("{}: {error}", path.display())),
                }
            }
            Err(error) => self.notice_error(format!("{}: {error}", path.display())),
        }
    }

    /// Save one tab; alse when the reader cancels the save dialog.
    pub(crate) fn save_tab(&mut self, index: usize) -> bool {
        let untitled = self.state.get(index).is_some_and(|state| state.file.untitled);
        self.active = index;
        self.render = None;
        if untitled {
            self.save_as();
        } else {
            self.save();
        }
        !self.state.get(index).is_some_and(|state| state.edit.dirty)
    }

    /// Save every dirty tab; alse when the reader cancels a save dialog.
    pub(crate) fn save_all_dirty(&mut self) -> bool {
        for index in 0..self.tabs.len() {
            let (dirty, untitled) = match self.state.get(index) {
                Some(state) => (state.edit.dirty, state.file.untitled),
                None => continue,
            };
            if !dirty {
                continue;
            }
            self.active = index;
            self.render = None;
            if untitled {
                self.save_as();
                if self.state.get(index).is_some_and(|state| state.edit.dirty) {
                    return false;
                }
            } else {
                self.save();
            }
        }
        true
    }

    /// Rename in place: the buffer is kept (unsaved edits survive) and the
    /// configuration choice is re-evaluated because the suffix may have changed.
    pub(crate) fn apply_rename(&mut self, index: usize, name: String) {
        let name = name.trim().to_owned();
        if name.is_empty() {
            return;
        }
        if self.state.get(index).is_some_and(|state| state.file.untitled) {
            if let Some(doc) = self.tabs.get_mut(index) {
                doc.rename_to(PathBuf::from(&name));
            }
            if let Some(state) = self.state.get_mut(index) {
                state.edit.dirty = true;
                state.file.view_config = None;
                state.file.edit_config = None;
            }
            self.render = None;
            return;
        }
        let old = match self.tabs.get(index).map(|doc| doc.source().clone()) {
            Some(Source::Direct(path)) => path,
            _ => return,
        };
        let Some(parent) = old.parent() else {
            return;
        };
        let target = parent.join(&name);
        if target == old {
            return;
        }
        match std::fs::rename(&old, &target) {
            Ok(()) => {
                if let Some(doc) = self.tabs.get_mut(index) {
                    doc.rename_to(target);
                }
                if let Some(state) = self.state.get_mut(index) {
                    state.file.view_config = None;
                    state.file.edit_config = None;
                }
                self.render = None;
                self.notice_info(format!("已重命名为 {name}"));
            }
            Err(error) => self.notice_error(format!("重命名失败：{error}")),
        }
    }

    pub(crate) fn active_text(&self) -> Option<(PathBuf, String)> {
        let doc = self.tabs.get(self.active)?;
        let Data::Text(text) = doc.data() else {
            return None;
        };
        let Source::Direct(path) = doc.source() else {
            return None;
        };
        // The viewer may hold more than the loaded window (a roped file), so its
        // model wins when it exists.
        let body = match self.state.get(self.active).and_then(|state| state.edit.editor.as_ref()) {
            Some(doc) => doc.text().into_owned(),
            None => text.text.clone(),
        };
        Some((path.clone(), body))
    }
}

pub(crate) fn first_window_bytes() -> usize {
    std::env::var("JUST_OPEN_WINDOW")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(WINDOW_BYTES)
}

/// The first few kilobytes of a file, for deciding whether it is text at all.
///
/// `encoding::looks_binary` only looks at a sample anyway, and reading a gigabyte to answer a
/// question about its first pages is what made opening a big file feel slow.
const HEAD_BYTES: usize = 8 * 1024;

fn read_head(path: &std::path::Path) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut buffer = vec![0u8; HEAD_BYTES];
    let mut file = std::fs::File::open(path).ok()?;
    let read = file.read(&mut buffer).ok()?;
    buffer.truncate(read);
    Some(buffer)
}

#[cfg(test)]
mod head_tests {
    use super::{HEAD_BYTES, read_head};

    fn sample(name: &str, bytes: usize) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(name);
        std::fs::write(&path, vec![b'a'; bytes]).expect("a file to read");
        path
    }

    #[test]
    fn only_the_head_of_a_file_is_read() {
        let path = sample("jo-head-big.txt", 200_000);
        let head = read_head(&path).expect("a head");
        assert_eq!(head.len(), HEAD_BYTES, "reading less than the sample would miss a binary");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_missing_file_has_no_head() {
        let path = std::env::temp_dir().join("jo-head-missing.txt");
        let _ = std::fs::remove_file(&path);
        assert!(read_head(&path).is_none());
    }
}
