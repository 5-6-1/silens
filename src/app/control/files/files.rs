//! Opening, saving, and renaming documents.

use std::path::PathBuf;

use crate::i18n::{self, Val};

use crate::{
    App, CONFIGURES, Data, Document, ForcedReadOnly, Kind, MAX_EDIT_BYTES, Mode, Sidebar, Source,
    TabState, configure,
};

impl App {
    /// A `file://` link was clicked: open it as a tab, or say why it cannot be.
    pub(crate) fn follow_file_link(&mut self, path: &std::path::Path) {
        if path.exists() {
            self.open(path.to_path_buf());
        } else {
            self.notice_info(i18n::tf(
                "notice-link-missing",
                &[("path", Val::Str(path.display().to_string()))],
            ));
        }
    }

    pub(crate) fn open(&mut self, path: PathBuf) {
        // A Windows shortcut opens as the thing it points at: a reader who double-clicks a
        // shortcut to a folder expects the folder, not a refusal to read a binary file.
        let path = if super::shortcut::is_shortcut(&path) {
            match super::shortcut::resolve(&path) {
                Some(target) if target.exists() => target,
                Some(target) => {
                    self.notice_info(i18n::tf(
                        "notice-shortcut-missing",
                        &[("path", Val::Str(target.display().to_string()))],
                    ));
                    return;
                }
                None => {
                    self.notice_info(i18n::tf(
                        "notice-shortcut-unreadable",
                        &[("path", Val::Str(path.display().to_string()))],
                    ));
                    return;
                }
            }
        } else {
            path
        };
        // Any file opens. Whether the bytes are text is a property of the content, not of the
        // suffix — the suffix only picks the configuration — so the head is read once here and
        // carried into the tab. A binary file under a text configuration then draws a notice
        // where the body would be, instead of a page of replacement characters. Only the head is
        // read: reading the whole file here cost about a second per gigabyte, on every open,
        // before anything was mapped.
        // The suffix decides for the formats nothing here can decode: a PDF whose bytes happen
        // to be printable ASCII is still a PDF, and used to open as text while the same PDF with
        // a compressed stream opened as binary — one suffix, two answers.
        let by_name = Kind::from(&path);
        let binary = matches!(by_name, Kind::Binary)
            || super::files_window::read_head(&path)
                .is_some_and(|head| crate::encoding::decode(&head).binary);
        // A file already open switches to its tab: a second view of the same file is two caret
        // positions and two undo histories for one buffer, and the reader asked for neither.
        let mut reuse = None;
        if let Some(index) = self
            .tabs
            .iter()
            .position(|doc| matches!(doc.source(), Source::Direct(open) if open == &path))
        {
            // A tab the session brought back but never read: this open is exactly what fills it,
            // so fall through and let the load land in the slot the shell already holds.
            if self.state.get(index).is_some_and(|state| state.file.unread) {
                reuse = Some(index);
            } else {
                self.leave_settings();
                self.focus_tab(index);
                // The tab already knows which side it is on; forcing the edit side here switched
                // a PNG to 默认 (its bytes as text) just because the reader asked for it twice.
                let mode = self.state.get(index).map_or(Mode::Edit, |state| state.file.mode);
                self.set_mode(mode);
                self.ensure_side();
                self.sync_settings_open();
                return;
            }
        }
        // A folder becomes the sidebar root instead of a page-sized list tab.
        if path.is_dir() {
            self.sidebar = Some(Sidebar::new(path.clone()));
            self.sidebar_open = true;
            self.settings.last_path = Some(path);
            self.persist();
            self.notice_info(i18n::t("notice-folder-opened"));
            return;
        }

        // An archive is walked into, so it has to be built as what it is. `Document::open` is the
        // text-only door and always answers `Text`, which is why every zip arrived as a binary
        // page instead of a member list.
        let opened = if matches!(by_name, Kind::Container) {
            Document::new(&path)
        } else {
            Document::open(&path)
        };
        match opened {
            Ok(mut doc) => {
                // Resolve the configuration from the suffix before touching the
                // bytes: binary formats (PDF, images) must not be decoded as text.
                let suffix = path.extension().map(|ext| ext.to_string_lossy().to_ascii_lowercase());
                let config_index = crate::app::startup::resolve_config(
                    suffix.as_deref(),
                    doc.size(),
                    &self.settings.config_for,
                );

                let loads_text = configure(config_index).loads_text();
                // A binary file has nothing to load as text — unless the configuration is one
                // that renders raw bytes (an image), which is why the suffix is consulted.
                let binary_page = binary && !configure(config_index).renders_binary();
                let loaded = if doc.kind() == Kind::Container {
                    doc.load_container()
                } else if binary_page {
                    if let Data::Text(text) = doc.data_mut() {
                        text.eof = true;
                    }
                    Ok(())
                } else if loads_text {
                    doc.load_text_window(0, super::files_window::first_window_bytes())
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
                        self.leave_settings();
                        self.tabs.push(doc);
                        self.state.push(TabState::default());
                        self.focus_tab(self.tabs.len() - 1);
                        self.sync_settings_open();
                        // A file opens on the side its configuration belongs to: text in
                        // the editor, a presentation rendered.
                        // A file opens on the edit side whenever the format has one -
                        // that is the rule - and each side resolves its own
                        // configuration from there.
                        let suffix = self.active_suffix();
                        let has_editor = CONFIGURES.iter().any(|configure| {
                            (configure.admits(suffix.as_deref()) || configure.any_suffix())
                                && configure.aspect().edits()
                                && configure.loads_text()
                        });
                        self.mode =
                            if has_editor && !binary_page { Mode::Edit } else { Mode::View };
                        // The one runtime switch records the decision `resolve_config` made.
                        self.switch_config(config_index);
                        // A big file opens under the large-file guard so the window appears at
                        // once; its read is asked for here and starts after the first screen.
                        let forced =
                            self.tabs[self.active].size() >= crate::READ_ONLY_BYTES && !binary_page;
                        if forced && let Some(state) = self.state.get_mut(self.active) {
                            state.file.forced_read_only = ForcedReadOnly::Large;
                        }
                        if self.tabs[self.active].size() >= crate::READ_ONLY_BYTES
                            && !binary_page
                            && self.settings.auto_load_large
                            && let Some(state) = self.state.get_mut(self.active)
                            && state.file.readonly != Some(true)
                        {
                            state.view.pending_load = Some(std::time::Instant::now());
                        }
                        self.ensure_side();
                        self.force_mode();
                        self.last_active = Some(self.active);
                        let generation = self.next_gen;
                        self.next_gen += 1;
                        // The baseline comes from the same constructor the render side uses;
                        // here only the loaded window is in hand, so it is the provisional one
                        // that a buffer replaces when the tab is opened for editing.
                        let saved = match self.tabs[self.active].data() {
                            Data::Text(text) => {
                                crate::app::edit::buffer::window_baseline(&text.text, text.crlf)
                            }
                            _ => crate::Snapshot::default(),
                        };
                        if let Some(state) = self.state.get_mut(self.active) {
                            // A read-only tab keeps the file mapped: the status bar can then report
                            // the real line count without the rope holding the bytes.
                            if state.file.forced_read_only == ForcedReadOnly::Large
                                && !binary_page
                                && let Ok(mapped) = crate::app::mapped::Mapped::open(&path)
                            {
                                crate::timing(&format!("mapped: {} lines", mapped.line_count()));
                                state.file.mapped = Some(std::sync::Arc::new(mapped));
                            }
                            // Recorded through the one switch, never written here: a second writer
                            // is how a tab ends up on a configuration nobody chose.
                            state.edit.generation = generation;
                            state.file.binary = Some(binary);
                            state.edit.saved = saved;
                            state.view.edit_pending = true;
                            state.view.render_pending = true;
                            let stamp = std::fs::metadata(&path).ok();
                            state.file.mtime = stamp.as_ref().and_then(|meta| meta.modified().ok());
                            state.file.disk_len = stamp.as_ref().map_or(0, std::fs::Metadata::len);
                            state.view.caret_placed = false;
                        }
                        // The rule: a file opens on the edit side whenever the format has an
                        // editor; a huge file starts rendered, and a format with no editor (an
                        // image, a renderer-only format) has no edit side to open on.
                        // Not text at all means no edit side, whatever the suffix claims: a PNG
                        // is looked at, never typed into.
                        // A configuration that edits opens on the side it opens on: a page
                        // written through its rendered face opens turned over. Forcing the edit
                        // side here is what showed a markdown page as its source.
                        let mode = if has_editor
                            && !huge
                            && !binary
                            && configure(config_index).opens_editing()
                        {
                            Mode::Edit
                        } else {
                            Mode::View
                        };
                        self.set_mode(mode);
                        self.ensure_side();
                        self.force_mode();
                        self.focus_editor = !huge;
                        self.settings.last_path = Some(path.clone());
                        // Back where the reader left off. Set last, because choosing the
                        // configuration rebuilds the tab and would wipe the request.
                        if !binary_page {
                            self.land_where_left(self.active);
                        }
                        // `persist` also records the session, so the tab comes back.
                        self.persist();
                        // A crash may have left newer text than the file holds.
                        if !binary_page {
                            self.restore_backup(self.active);
                        }
                        // A shell from the last session has just been read: put the loaded tab
                        // where the shell was, so the tab keeps its place in the row and its
                        // remembered caret instead of jumping to the end of the strip.
                        if let Some(slot) = reuse {
                            let loaded = self.active;
                            self.tabs.swap(slot, loaded);
                            self.state.swap(slot, loaded);
                            self.tabs.truncate(self.tabs.len() - 1);
                            let len = self.state.len();
                            self.state.truncate(len - 1);
                            self.focus_tab(slot);
                            if let Some(state) = self.state.get_mut(slot) {
                                state.file.unread = false;
                            }
                        }
                        self.sync_settings_open();
                    }
                    Err(error) => self.notice_error(format!("{}: {error}", path.display())),
                }
            }
            Err(error) => self.notice_error(format!("{}: {error}", path.display())),
        }
    }

    /// Save one tab; false when the reader cancels the save dialog.
    pub(crate) fn save_tab(&mut self, index: usize) -> bool {
        let untitled = self.state.get(index).is_some_and(|state| state.file.untitled);
        self.focus_tab(index);
        if untitled {
            self.save_as();
        } else {
            self.save();
        }
        !self.state.get(index).is_some_and(|state| state.edit.dirty)
    }

    /// Rename in place: the buffer is kept (unsaved edits survive) and the configuration the tab
    /// is shown in is kept with it. A rename is not a request to change the page — see
    /// [`super::rename`] for what the suffix is still allowed to do.
    pub(crate) fn apply_rename(&mut self, index: usize, name: String) {
        let name = name.trim().to_owned();
        if name.is_empty() {
            return;
        }
        let before = self.suffix_of(index);
        let shown = self.resolved_config_for(index);
        if self.state.get(index).is_some_and(|state| state.file.untitled) {
            if let Some(doc) = self.tabs.get_mut(index) {
                doc.rename_to(PathBuf::from(&name));
            }
            if let Some(state) = self.state.get_mut(index) {
                state.edit.dirty = true;
            }
            self.keep_config(index, before, shown);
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
        match super::rename::move_without_overwrite(&old, &target) {
            Ok(()) => {
                if let Some(doc) = self.tabs.get_mut(index) {
                    doc.rename_to(target);
                }
                self.keep_config(index, before, shown);
                self.notice_info(i18n::tf(
                    "notice-renamed",
                    &[("name", Val::Str(name.to_owned()))],
                ));
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                self.notice_error(i18n::t("notice-rename-exists").to_owned())
            }
            Err(error) => self.notice_error(i18n::tf(
                "notice-rename-failed",
                &[("error", Val::Str(error.to_string()))],
            )),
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
