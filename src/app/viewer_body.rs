//! The App side of the viewer: tabs, models, and what to persist after a frame.
//!
//! `viewer.rs` knows how to draw and edit one document; this file knows which document,
//! where its text comes from, and how the result reaches the save path.

use super::doc::Doc;
use super::viewer::{ViewSettings, view};
use crate::*;
impl crate::App {
    /// Draw the active tab through the unified viewer.
    pub(crate) fn viewer_body(&mut self, ui: &mut egui::Ui, editable: bool) {
        let index = self.active;
        // `Ctrl-c` needs the file's comment token, and the keys run during this frame's apply,
        // so publish it before the viewer takes the keys.
        super::helix_comment::publish(ui.ctx(), self.active_path().as_deref());
        // `>` and `<` indent by the file's own unit (Rust four spaces, data two, unknown one),
        // which only this frame knows because only it knows the path.
        super::helix_indent::publish(ui.ctx(), self.active_path().as_deref());
        // A binary file under a text configuration has no text to draw: the notice takes the
        // place of the body. Checked before anything is measured, because there is nothing to
        // measure — and the image configuration (or any other renderer) never reaches here.
        if self.state.get(index).is_some_and(|state| state.file.binary == Some(true))
            && !CONFIGURES[self.resolved_config()].renders_binary()
        {
            let Some(doc) = self.tabs.get(index) else {
                return;
            };
            let path = match doc.source() {
                Source::Direct(path) => Some(path.clone()),
                _ => None,
            };
            super::binary_body::binary_body(ui, path.as_deref(), doc.size());
            return;
        }
        let font_size = self.body_size();
        // One search per query change; the frame only reads the cache.
        let matches = self.current_matches().to_vec();

        let current_match = self.find.current;
        let highlight = self.active_highlight_suffix();
        // While the find bar is open, Enter belongs to it, not to the document.
        let block_enter = self.find.open;
        // Enter carries indentation only where the file is code: `highlight` is the grammar the
        // highlighter chose, and prose has none. The unit is the reader's Tab setting.
        let indent_unit = self.settings.indent_unit();
        let indent = highlight.as_ref().map(|_| indent_unit.as_str());
        // The configuration's typography, read before anything is borrowed mutably.
        let font = self.body_font();
        // Asked before the document is borrowed: whether this tab paints a mapping.
        let read_only = CONFIGURES[self.resolved_config()].read_only();
        let wrap_on = self.body_wrap();
        // Borrowed grammars paint their own keywords, not this language's; the word list comes
        // from the suffix, because a `.mojo` file and a `.py` file share the Python grammar.
        let overlay =
            self.suffix_of(index).and_then(|suffix| crate::highlight_overlay::for_token(&suffix));
        // The words a language reserves, by the syntax this tab is coloured with. Read before
        // the tab state is borrowed mutably.
        let keywords = crate::app::complete_words::keywords(
            self.suffix_of(index).or_else(|| highlight.clone()).as_deref().unwrap_or_default(),
        );
        let symbols: Vec<String> = self
            .state
            .get(index)
            .and_then(|state| state.view.outline.as_deref())
            .map(|entries| entries.iter().map(|entry| entry.text.clone()).collect())
            .unwrap_or_default();
        let Some(doc) = self.tabs.get_mut(index) else {
            return;
        };
        let path = match doc.source() {
            Source::Direct(path) => Some(path.clone()),
            _ => None,
        };
        // The *document's* size decides the backend. Using the loaded window's length
        // gave an 80 MB file a 64 KB model, which is why scrolling stopped at line 544.
        let file_size = doc.size();
        let Data::Text(text) = doc.data_mut() else {
            return;
        };
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        state.view.syntax.set_overlay(overlay);
        // The document is built once per tab; a reload clears it (see `reload_tab`).
        // When the loaded window is not the whole file, the model reads the file so
        // the reader can browse and edit all of it, not just 64 KB.
        let whole_loaded = text.eof;
        // The backend follows the *size*, not how much happens to be loaded: a 7 MB
        // `Whole` buffer scanned its way to every caret offset (`char_indices().nth`),
        // which cost ~100 ms per keystroke.
        // One backend: the model always reads the whole file through the rope.
        let big = true;
        let _ = (file_size, whole_loaded);
        // One backend for an editable document: the whole file in a rope. Read-only is the
        // exception — it paints the mapping, so a 500 MB file never enters this process.
        if read_only && state.edit.editor.is_none() {
            // Re-map on demand: a save drops the mapping (Windows will not write a mapped file),
            // so coming back to 只读 has to be able to build it again from the path.
            if state.file.mapped.is_none()
                && let Some(path) = path.as_deref()
                && let Ok(mapped) = crate::app::mapped::Mapped::open(path)
            {
                state.file.mapped = Some(std::sync::Arc::new(mapped));
            }
            if let Some(mapped) = state.file.mapped.clone() {
                state.edit.editor = Some(Doc::from_mapped(mapped));
            }
        }
        // Read before the model borrows `state`: the modified mark compares against these.
        let saved = state.edit.saved;
        if state.edit.editor.is_none() {
            let created = if big
                && !read_only
                && let Some(path) = path.as_deref()
                && let Ok(loaded) = Doc::load(path)
            {
                loaded
            } else {
                Doc::new(text.text.clone())
            };
            // The snapshot is taken from the *model*, once, while the tab is clean. Taking it
            // from the window made a CRLF file look modified for ever: the window keeps its
            // `\r` and the rope folds it away, so the two lengths never agreed.
            if !state.edit.dirty {
                state.edit.saved = Snapshot::of(&created.text(), text.crlf);
            }
            state.edit.editor = Some(created);
        }
        // Put the reader back where they were: switching 只读 <-> 默认 rebuilds the document, and
        // landing on line 1 of a 150 MB file is the opposite of seamless.
        if let Some((row, column)) = state.view.keep_caret.take()
            && let Some(doc) = state.edit.editor.as_mut()
        {
            let caret = doc.index_of(row, column).min(doc.len());
            doc.move_caret(caret, false);
            state.view.reveal = Some(caret);
        }
        let doc_state = state.edit.editor.as_mut().expect("the model was just built");
        // A reload, a switch of configuration, or a save can change the line count under the
        // folds; reconciling here is what keeps a fold from pointing at a row that is gone.
        state.view.folds.sync(doc_state.line_count());
        // Folds the reader had when the file was last closed, once the document they name exists.
        if let Some(pairs) = state.view.folds_wanted.take() {
            state.view.folds.restore(&pairs, doc_state.line_count());
        }
        let rows_before = doc_state.line_count();
        // The wrap index of a mapping is measured on its own thread: a 500 MB file needs four
        // million rows measured, and stepping 256 rows per frame took seconds of frames.
        if wrap_on
            && let Some(map) = state.view.wrap_cache.as_mut()
            && !map.is_complete()
        {
            if state.view.wrap_tail.is_none()
                && let Some(mapped) = doc_state.mapped_arc()
            {
                let (usable, metrics, rows, from) =
                    (map.usable(), map.metrics(), map.rows(), map.measured());
                state.view.wrap_tail = Some(super::job::Batch::<super::wrap_map::Measured>::spawn(
                    "wrap index",
                    0,
                    move |sender, _| {
                        super::wrap_map::measure_mapping(
                            mapped, usable, metrics, rows, from, &sender,
                        );
                    },
                ));
            }
            let mut finished = false;
            if let Some(tail) = state.view.wrap_tail.as_mut() {
                let alive = tail.drain(|batch| map.push_measured(batch));
                finished = !alive;
            }
            if map.is_complete() || finished {
                state.view.wrap_tail = None;
            }
        }
        state.view.edit_pending = false;
        // A different appearance means different colours baked into every galley.
        if state.view.cached_dark != crate::theme::snapshot_is_dark() {
            state.view.cached_dark = crate::theme::snapshot_is_dark();
            state.view.rows.clear();
        }
        // Which keys move and which keys type is a setting, not a per-view fact.
        super::helix_run::publish(
            ui.ctx(),
            self.settings.key_mode == crate::settings::KeyMode::Helix,
        );
        let settings = &mut ViewSettings {
            font_size,
            font,
            palette: theme::active(),
            offset: state.view.edit_offset,
            x_offset: state.view.x_offset,
            editable,
            highlight,
            matches: &matches,
            current_match,
            rows: &mut state.view.rows,
            block_enter,
            indent,
            // No row cap any more: the index is measured a budget at a time, so even a 500 MB
            // file becomes wrap-ready after a few seconds of frames.
            wrap_enabled: wrap_on,
            wrap_cache: &mut state.view.wrap_cache,
            wrap_width: &mut state.view.wrap_width,
            wrap_pin: Some(&mut state.view.wrap_pin),
            // A worker fills the index for a mapping; the frame then never blocks on it.
            wrap_measured_elsewhere: state.view.wrap_tail.is_some(),
            folds: Some(&mut state.view.folds),
            syntax: Some(&mut state.view.syntax),
            followed: &mut state.view.followed_caret,
            row_width: Some(&mut state.view.row_width),
            // Rainbow brackets are built as the view walks down the file, so the index starts
            // empty and knows how many rows it is for on its first frame.
            brackets: Some(state.view.brackets.get_or_insert_default()),
            // Only a tab the reader can type into offers a list; a mapping has no editor and a
            // read-only page has nothing to complete into.
            complete: editable.then_some(&mut state.view.complete),
            symbols: &symbols,
            keywords,
        };
        let outcome = view(ui, doc_state, index, settings);
        state.view.wrap_phase = outcome.wrap;
        // An action picked from the right-click menu, applied after the model is free again.
        let menu = outcome.menu;
        if let Some(row) = outcome.fold_toggle {
            state.view.folds.toggle(doc_state, row);
            ui.ctx().request_repaint();
        }
        if outcome.changed || doc_state.take_changed() {
            // One judgement, shared with `App::recompute_dirty`; it is inline here because the
            // model is already borrowed.
            // A different length is proof; the same length is settled by the worker.
            if doc_state.len() != saved.len {
                state.edit.dirty = true;
            } else if state.edit.hash_job.is_none() {
                state.edit.dirty = saved.differs_from(doc_state, text.crlf);
            }
            // Anything derived from the text is stale now. The wrap index is *patched*
            // rather than dropped: re-measuring the caret's row costs a millisecond, while
            // rebuilding costs seconds on a big file — and that used to run on every key.
            self.next_gen = self.next_gen.wrapping_add(1);
            state.edit.generation = self.next_gen;
            let rows = doc_state.line_count();
            // A fold has to follow the lines it covers: an edit above moves it, an edit inside
            // opens it, an edit below leaves it alone.
            let caret_row = doc_state.line_col(doc_state.caret()).0;
            state.view.folds.after_edit(caret_row, rows as i64 - rows_before as i64, rows);
            // A comment or a string may have opened or closed on the edited row, so every
            // state saved below it is a guess; the next frame walks them again.
            state.view.syntax.clear();
            match state.view.wrap_cache.as_mut() {
                Some(map) if map.rows() == rows => {
                    let row = doc_state.line_col(doc_state.caret()).0;
                    map.note_row_changed(doc_state, row);
                }
                _ => state.view.wrap_cache = None,
            }
        }
        if std::env::var_os("JUST_OPEN_TIMING").is_some() {
            eprintln!("[viewer] offset={:.1}", outcome.offset);
        }
        state.view.edit_offset = outcome.offset;
        state.view.x_offset = outcome.x_offset;
        // An index that stopped at a row it cannot cover leaves the rest of that row undrawn:
        // drop it, so turning wrap back on measures afresh instead of reusing a truncated map.
        let long_row = outcome.long_row;
        if long_row.is_some() {
            state.view.wrap_cache = None;
        }
        // The right-click menu answers with an action, exactly like the menu bar: applying it
        // here means the model has been let go of, so it can rebuild the document it touches.
        if let Some(action) = menu {
            self.apply(action, ui.ctx());
        }
        // Wrap cannot show a row longer than the index covers, so the tab goes back to
        // horizontal scrolling and the reader is told which row made that necessary — the
        // alternative was a page that quietly ended mid-row.
        if let Some(row) = long_row {
            self.set_parameter("wrap", 0.0);
            self.notice_error(format!(
                "第 {} 行太长（超过 {} 个字符），这一页改用横向滚动",
                row + 1,
                super::wrap_map::LINE_CAP
            ));
        }
        // A prefix key opens the list of keys that may follow it, as Helix does; the card owns
        // the arrows, Enter and Escape while it is up.
        if let Some(mut menu) = super::helix_run::menu(ui.ctx()) {
            match super::helix_menu::show(ui.ctx(), &mut menu) {
                // hx's `<space>f`: its own picker over the directory, not the system dialog.
                Some(super::helix_menu::Action::PickFile) => {
                    super::helix_run::close_menu(ui.ctx());
                    let start = super::helix_picker::start_dir(self.active_path().as_deref());
                    super::helix_picker::open(ui.ctx(), start);
                }
                // hx's buffer picker: the tabs that are open, chosen like any other card row.
                Some(super::helix_menu::Action::Buffers) => {
                    let names: Vec<String> =
                        self.tabs.iter().map(|tab| tab.name().to_owned()).collect();
                    super::helix_run::set_menu(ui.ctx(), super::helix_menu::Menu::buffers(&names));
                }
                Some(super::helix_menu::Action::Buffer(index)) => {
                    super::helix_run::close_menu(ui.ctx());
                    if index < self.tabs.len() {
                        self.active = index;
                        self.render = None;
                    }
                }
                Some(super::helix_menu::Action::Undo) => {
                    super::helix_run::close_menu(ui.ctx());
                    self.run(super::op::Op::Undo);
                }
                Some(super::helix_menu::Action::Redo) => {
                    super::helix_run::close_menu(ui.ctx());
                    self.run(super::op::Op::Redo);
                }
                Some(super::helix_menu::Action::Save) => {
                    super::helix_run::close_menu(ui.ctx());
                    self.save();
                }
                Some(super::helix_menu::Action::Close) => super::helix_run::close_menu(ui.ctx()),
                None => super::helix_run::set_menu(ui.ctx(), menu),
            }
        }
        // `"` opens the list of registers while it waits for its name, the way hx's
        // `select_register` shows its "Select register" card.
        super::helix_register::set_path(ui.ctx(), self.active_path());
        super::helix_register::show(ui.ctx());
        super::helix_command::show(ui.ctx());
        super::helix_command_run::run(self, ui.ctx());
        // hx's `<space>f`: the picker card, and the file it hands back.
        super::helix_picker::show(ui.ctx());
        if let Some(path) = super::helix_picker::take(ui.ctx()) {
            self.open(path);
        }
        // `gn` / `gp`: the buffer switch the keys parked while the translator ran.
        match super::helix_tabs::take(ui.ctx()) {
            Some(true) => self.next_tab(),
            Some(false) => self.previous_tab(),
            None => {}
        }
        // A jump out of `Ctrl-o` / `Ctrl-i` can land in another tab, and this is where tabs live.
        super::helix_jump::set_tab(ui.ctx(), self.active);
        if let Some(tab) = super::helix_jump::take_tab(ui.ctx()) {
            self.active = tab.min(self.tabs.len().saturating_sub(1));
            self.render = None;
        }
    }
}
