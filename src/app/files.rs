//! Opening, saving, and renaming documents.

use crate::configure::Aspect;
use std::path::PathBuf;

use crate::{
    App, CONFIGURES, Data, Document, Kind, MAX_EDIT_BYTES, Mode, Sidebar, Source, TabState,
    WINDOW_BYTES, describe, text_hash,
};

impl App {
    /// A `file://` link was clicked: open it as a tab, or say why it cannot be.
    pub(crate) fn follow_file_link(&mut self, path: &std::path::Path) {
        if path.exists() {
            self.open(path.to_path_buf());
        } else {
            self.hint = Some(format!("链接指向的文件不存在：{}", path.display()));
        }
    }

    pub(crate) fn open(&mut self, path: PathBuf) {
        // A binary file is not a document with a strange encoding: say so, instead of opening a
        // window of replacement characters and letting the reader work it out.
        if let Ok(head) = std::fs::read(&path)
            && super::encoding::decode(&head).binary
        {
            self.hint =
                Some(format!("{} 看起来是二进制文件（不是文本），不打开。", path.display()));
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
            self.status = "已打开文件夹".to_owned();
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
                        self.status = describe(&doc);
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
                                state.mapped = Some(std::sync::Arc::new(mapped));
                            }
                            // The size decided the configuration before the side did; recording it
                            // keeps `resolved_config` from re-deriving a suffix default over it.
                            match CONFIGURES[config_index].aspect() {
                                Aspect::Edit => state.edit_config = Some(config_index),
                                Aspect::Render => state.view_config = Some(config_index),
                            }
                            state.generation = generation;
                            state.baseline = baseline;
                            state.baseline_len = match self.tabs[self.active].data() {
                                Data::Text(text) => text.text.len(),
                                _ => 0,
                            };
                            state.edit_pending = true;
                            state.render_pending = true;
                            let stamp = std::fs::metadata(&path).ok();
                            state.mtime = stamp.as_ref().and_then(|meta| meta.modified().ok());
                            state.disk_len = stamp.as_ref().map_or(0, std::fs::Metadata::len);
                            state.caret_placed = false;
                        }
                        // The rule: a file opens on the edit side whenever the
                        // format has an editor; only a huge file starts rendered.
                        self.mode = if huge { Mode::View } else { Mode::Edit };
                        self.ensure_side();
                        self.force_mode();
                        self.render = None;
                        self.focus_editor = !huge;
                        self.settings.last_path = Some(path.clone());
                        // `persist` also records the session, so the tab comes back.
                        self.persist();
                    }
                    Err(error) => self.status = format!("{}: {error}", path.display()),
                }
            }
            Err(error) => self.status = format!("{}: {error}", path.display()),
        }
    }

    /// Save one tab; alse when the reader cancels the save dialog.
    pub(crate) fn save_tab(&mut self, index: usize) -> bool {
        let untitled = self.state.get(index).is_some_and(|state| state.untitled);
        self.active = index;
        self.render = None;
        if untitled {
            self.save_as();
        } else {
            self.save();
        }
        !self.state.get(index).is_some_and(|state| state.dirty)
    }

    /// Save every dirty tab; alse when the reader cancels a save dialog.
    pub(crate) fn save_all_dirty(&mut self) -> bool {
        for index in 0..self.tabs.len() {
            let (dirty, untitled) = match self.state.get(index) {
                Some(state) => (state.dirty, state.untitled),
                None => continue,
            };
            if !dirty {
                continue;
            }
            self.active = index;
            self.render = None;
            if untitled {
                self.save_as();
                if self.state.get(index).is_some_and(|state| state.dirty) {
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
        if self.state.get(index).is_some_and(|state| state.untitled) {
            if let Some(doc) = self.tabs.get_mut(index) {
                doc.rename_to(PathBuf::from(&name));
            }
            if let Some(state) = self.state.get_mut(index) {
                state.dirty = true;
                state.view_config = None;
                state.edit_config = None;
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
                    state.view_config = None;
                    state.edit_config = None;
                }
                self.render = None;
                self.hint = Some(format!("已重命名为 {name}"));
            }
            Err(error) => self.status = format!("重命名失败：{error}"),
        }
    }

    pub(crate) fn save(&mut self) {
        // A partially loaded file is normal now: saving rewrites the loaded window
        // and copies the rest of the file through unchanged.
        if self.state.get(self.active).is_some_and(|state| state.untitled) {
            self.save_as();
            return;
        }
        // The model holds the whole file, so its text *is* the file. Splicing the loaded
        // window here would write 64 KB and drop every edit outside it.
        // Warn once: a file changed under a dirty tab is a choice, and overwriting it on the
        // first Ctrl+S takes that choice away. The second save proceeds.
        if std::env::var_os("JUST_OPEN_SAVE_TRACE").is_some() {
            eprintln!(
                "[save] conflict={} active={}",
                self.conflicts.contains(&self.active),
                self.active
            );
        }
        if self.conflicts.remove(&self.active) {
            self.hint = Some("文件在磁盘上被修改过；再按一次保存将覆盖外部改动".to_owned());
            return;
        }
        let Some((path, text)) = self.active_text() else {
            return;
        };
        // The model normalises line endings, so the file's own style is restored on the way
        // out; a file that was CRLF stays CRLF. The baseline is recorded from the *model* text,
        // though: the undo check compares it with `Doc::len`, and counting the written bytes
        // made the two lengths unequal, which silently switched that check off for every CRLF
        // file — undo everything and the tab still said "未保存".
        let line_ending_expanded = matches!(
            self.tabs.get(self.active).map(|doc| doc.data()),
            Some(Data::Text(window)) if window.crlf
        );
        let baseline = text_hash(&text);
        let length = text.len();
        let written = if line_ending_expanded { text.replace('\n', "\r\n") } else { text };
        // Windows refuses to write a file this process has mapped (os error 1224). A tab keeps
        // its mapping so a configuration switch can hand it back; for the write it has to go.
        if let Some(state) = self.state.get_mut(self.active) {
            state.mapped = None;
        }
        match std::fs::write(&path, written.as_bytes()) {
            Ok(()) => {
                self.hint = Some(format!("已保存 {}", path.display()));
                if let Some(state) = self.state.get_mut(self.active) {
                    state.dirty = false;
                    state.baseline = baseline;
                    state.baseline_len = length;
                    state.baseline_from_model = true;
                }
                self.conflicts.remove(&self.active);
            }
            Err(error) => {
                // A hint, not just `status`: a failed save that only touches the status line is
                // invisible next to the position, and the `--cmd` answer said "ok saved".
                self.hint = Some(format!("保存失败：{error}"));
                self.status = format!("保存失败：{error}");
            }
        }
    }

    pub(crate) fn save_as(&mut self) {
        let Some((path, text)) = self.active_text() else {
            return;
        };
        let name = if self.state.get(self.active).is_some_and(|state| state.untitled) {
            // Untitled tabs default to the bare name; the extension is the user's choice.
            "未命名".to_owned()
        } else {
            path.file_name().map_or_else(
                || "untitled.txt".to_owned(),
                |name| name.to_string_lossy().into_owned(),
            )
        };
        let Some(target) = rfd::FileDialog::new().set_file_name(name).save_file() else {
            return;
        };
        match std::fs::write(&target, text.as_bytes()) {
            Ok(()) => {
                // An untitled tab adopts the chosen file from now on.
                if self.state.get(self.active).is_some_and(|state| state.untitled) {
                    if let Ok(mut doc) = Document::open(&target)
                        && doc.load_text_window(0, first_window_bytes()).is_ok()
                    {
                        self.tabs[self.active] = doc;
                        if let Some(state) = self.state.get_mut(self.active) {
                            state.untitled = false;
                            state.dirty = false;
                        }
                    }
                } else if let Some(state) = self.state.get_mut(self.active) {
                    state.dirty = false;
                }
                self.hint = Some(format!("已保存 {}", target.display()));
            }
            Err(error) => self.status = format!("另存失败：{error}"),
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
        let body = match self.state.get(self.active).and_then(|state| state.editor.as_ref()) {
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
