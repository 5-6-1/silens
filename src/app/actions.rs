//! Commands, the keyboard map, and the mode helpers.

use crate::*;

use crate::configure::Aspect;

/// One line with a level added or removed; `None` when the line is already at the limit.
///
/// Four spaces for a tab, and Shift+Tab removes whichever the line actually uses. A line whose
/// text would not change is reported as `None` so the caller does not write a no-op edit.
pub(crate) fn indented(line: &str, direction: i32) -> Option<String> {
    let changed = if direction > 0 {
        format!("    {line}")
    } else {
        line.strip_prefix("    ").or_else(|| line.strip_prefix('\t'))?.to_owned()
    };
    Some(changed)
}

impl App {
    pub(crate) fn apply(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::NewFile => self.new_untitled(),
            Action::Rename => {
                if let Some(doc) = self.tabs.get(self.active) {
                    let name = doc.name().to_owned();
                    self.renaming = Some((self.active, name));
                    self.rename_focused = false;
                    self.notice_info("输入新文件名，回车确认（Esc 取消）".to_owned());
                }
            }
            Action::OpenFile => {
                if let Some(path) = rfd::FileDialog::new().pick_file() {
                    self.open(path);
                }
            }
            Action::OpenFolder => {
                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                    self.open(path);
                }
            }
            // Nothing in a read-only document can change, so there is nothing to save either.
            // `run` is the menu's door into the same intent `--cmd save` and the MCP adapter use,
            // so both show the same message (a failed save used to say `ok saved` remotely).
            Action::Save if self.editable() => {
                self.run(super::op::Op::Save);
            }
            Action::SaveAs if self.editable() => self.save_as(),
            Action::Save | Action::SaveAs => {
                self.notice_info("只读视图：先切到可编辑的配置".to_owned())
            }
            Action::CloseTab => self.request_close(self.active),
            Action::Quit => {
                if self.any_dirty() {
                    self.pending = Some(Pending::Quit);
                } else {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            Action::Undo if !self.editable() => {}
            // The model *is* the document, and it has its own history. Forwarding Ctrl+Z to the
            // widget undid a copy of the text: the characters came back but the document never
            // changed, so the tab stayed "未保存" no matter how far the reader undid.
            Action::Undo => self.undo_in_model(true),
            Action::Redo => self.undo_in_model(false),
            Action::SelectAll => self.send_shortcut(ctx, egui::Key::A),
            // The clipboard items come from the right-click menu; the keyboard reaches the same
            // code by turning Ctrl+C/X into an event, so this writes the selection out directly.
            Action::Copy => self.copy_selection(ctx, false),
            Action::Cut => self.copy_selection(ctx, true),
            Action::FoldBlock => self.fold_at_caret(),
            Action::UnfoldAll => self.unfold_all(),
            Action::Wrap => {
                // Waiting is a property of the configuration now, so toggling it here must
                // not touch the global default the other configurations fall back to.
                let index = self.resolved_config();
                let wrap =
                    self.config_values.get(index).and_then(|values| values.get("wrap")).copied();
                let wrap = wrap.map_or(self.settings.wrap, |value| value >= 0.5);
                self.config_values[index].insert("wrap", if wrap { 0.0 } else { 1.0 });
                self.typography_changed = true;
                self.persist();
            }
            Action::Shortcuts => self.show_shortcuts = true,
            Action::About => self.show_about = true,
            Action::Find => {
                // A selection is what the reader wants to find: pre-fill, as editors do.
                if let Some(selected) = self.selected_query() {
                    self.find.query = selected;
                    self.find.deep = false;
                    self.find.pending = Some(std::time::Instant::now());
                }
                self.find.open = true;
                self.find.focus_query = true;
            }
            Action::Goto => {
                self.goto_open = true;
                self.goto_focus = true;
            }
        }
    }

    pub(crate) fn handle_keys(&mut self, ctx: &egui::Context) {
        // Render mode still selects text, so the widget stays interactive; the
        // keyboard is what has to stay quiet, otherwise a keystroke would edit a
        // document the reader is only looking at.
        // A text field on the render side — the find bar, the font picker's search box — must
        // still receive typing, so the editing keys are only swallowed when nothing has focus.
        if !matches!(self.mode, Mode::Edit) && !ctx.egui_wants_keyboard_input() {
            ctx.input_mut(|input| {
                input.events.retain(|event| {
                    !matches!(
                        event,
                        egui::Event::Text(_)
                            | egui::Event::Paste(_)
                            | egui::Event::Cut
                            | egui::Event::Key {
                                key: egui::Key::Backspace
                                    | egui::Key::Delete
                                    | egui::Key::Enter
                                    | egui::Key::Tab,
                                ..
                            }
                    )
                });
            });
        }
        let command = ctx.input(|input| input.modifiers.command);
        let shift = ctx.input(|input| input.modifiers.shift);
        let pressed = |key| ctx.input(|input| input.key_pressed(key));
        if command && pressed(egui::Key::P) {
            self.quick =
                Some(QuickOpen { all: self.known_files(), focus: true, ..QuickOpen::default() });
        }
        // Nothing has been edited yet, so undo has nothing to restore - and the
        // widget would restore its initial state, dragging the caret to the first
        // character. Swallow the keystroke instead of forwarding it.
        let clean = self.state.get(self.active).is_some_and(|state| !state.dirty);
        // `!shift`: Ctrl+Shift+Z is redo; swallowing it left a clean document unable to redo.
        if clean && command && !shift && pressed(egui::Key::Z) {
            ctx.input_mut(|input| {
                input.events.retain(|event| {
                    !matches!(event, egui::Event::Key { key: egui::Key::Z, pressed: true, .. })
                });
            });
        }
        // Plain Ctrl+Z is the model's undo; unbound, it reached the widget, which undid a copy.
        if command && !shift && pressed(egui::Key::Z) {
            self.apply(Action::Undo, ctx);
        }
        // Redo is Ctrl+Shift+Z for anyone coming from an editor that uses it; the
        // editor widget only understands Ctrl+Y by itself.
        if command && shift && pressed(egui::Key::Z) {
            self.apply(Action::Redo, ctx);
        }

        if command && pressed(egui::Key::E) {
            self.toggle_mode();
        }
        // Zoom belongs to the configuration: only it knows what scale means.
        if command && (pressed(egui::Key::Plus) || pressed(egui::Key::Equals)) {
            self.zoom(configure::Action::Zoom(configure::Zoom::In));
        }
        if command && pressed(egui::Key::Minus) {
            self.zoom(configure::Action::Zoom(configure::Zoom::Out));
        }
        if command && pressed(egui::Key::Num0) {
            self.zoom(configure::Action::Zoom(configure::Zoom::Reset));
        }
        // Tab is indentation in an editor.
        if !command && pressed(egui::Key::Tab) && matches!(self.mode, Mode::Edit) {
            self.indent_selection(1);
        }
        if command && pressed(egui::Key::W) {
            self.request_close(self.active);
        }
        if command && pressed(egui::Key::Tab) {
            self.next_tab();
        }
        if command && pressed(egui::Key::B) && self.sidebar.is_some() {
            self.sidebar_open = !self.sidebar_open;
            self.persist();
        }
        if command && pressed(egui::Key::S) {
            self.save();
        }
        if command && pressed(egui::Key::R) {
            self.apply(Action::Rename, ctx);
        }
        if command && pressed(egui::Key::N) {
            self.new_untitled();
        }
        if command && pressed(egui::Key::O) {
            self.apply(Action::OpenFile, ctx);
        }
        if pressed(egui::Key::F4) {
            self.goto_open = true;
            self.goto_focus = true;
            self.goto_line.clear();
        }
        if pressed(egui::Key::F1) {
            self.show_shortcuts = true;
        }
        if command && pressed(egui::Key::F) {
            if self.find.open {
                self.close_find();
            } else {
                self.find.open = true;
            }
            self.find.focus_query = self.find.open;
        }
        if command && (pressed(egui::Key::G) || pressed(egui::Key::L)) {
            self.goto_open = true;
            self.goto_focus = true;
            self.goto_line.clear();
        }
        if self.find.open {
            let query_id = egui::Id::unique("find-query");
            let focused = ctx.memory(|memory| memory.has_focus(query_id));
            if focused && ctx.input(|input| input.key_pressed(egui::Key::Enter)) {
                let backwards = ctx.input(|input| input.modifiers.shift);
                self.step_match(!backwards);
            }
            if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
                self.close_find();
            }
        }

        if self.active_is_dir() {
            if pressed(egui::Key::ArrowDown)
                && let Some(state) = self.state.get_mut(self.active)
            {
                state.cursor = state.cursor.saturating_add(1);
            }
            if pressed(egui::Key::ArrowUp)
                && let Some(state) = self.state.get_mut(self.active)
            {
                state.cursor = state.cursor.saturating_sub(1);
            }
            if pressed(egui::Key::Space) {
                self.open_selected();
            }
        }
    }

    /// Inject a key chord so the focused text editor handles it as if pressed.
    pub(crate) fn send_shortcut_with(
        &self, ctx: &egui::Context, key: egui::Key, modifiers: egui::Modifiers,
    ) {
        ctx.input_mut(|input| {
            for pressed in [true, false] {
                input.events.push(egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers,
                });
            }
        });
    }

    pub(crate) fn send_shortcut(&self, ctx: &egui::Context, key: egui::Key) {
        self.send_shortcut_with(ctx, key, egui::Modifiers::COMMAND);
    }

    pub(crate) fn toggle_mode(&mut self) {
        // The side is a property of the configuration now, so switching means switching to the
        // configuration of the other aspect — and a file with only one aspect does not
        // switch at all.
        let wanted = match self.mode {
            Mode::Edit => Aspect::Render,
            Mode::View => Aspect::Edit,
        };
        if !self.has_config(wanted) {
            return;
        }
        self.mode = match wanted {
            Aspect::Render => Mode::View,
            Aspect::Edit => Mode::Edit,
        };
        // The mode belongs to the tab: record it there too, or the per-tab restore
        // silently undoes this switch on the next frame.
        let index = self.active;
        if let Some(state) = self.state.get_mut(index) {
            state.mode = self.mode;
        }
        self.render = None;
        self.focus_editor = matches!(self.mode, Mode::Edit);
    }

    /// Tab / Shift+Tab on the caret's line, the way a text editor behaves.
    ///
    /// The model is the document, so the indentation is inserted *there*; the old version edited
    /// the loaded window, and the change was silently discarded on the next model rebuild.
    pub(crate) fn indent_selection(&mut self, direction: i32) {
        let Some(doc) = self.state.get_mut(self.active).and_then(|state| state.editor.as_mut())
        else {
            return;
        };
        if doc.mapped_arc().is_some() {
            return;
        }
        let (row, _) = doc.line_col(doc.caret());
        let from = doc.index_of(row, 0);
        let line = doc.line_text(row);
        if line.is_empty() {
            return;
        }
        let to = from + line.len();
        let Some(changed) = indented(&line, direction) else {
            return;
        };
        doc.replace_range(from, to, &changed);
        self.recompute_dirty(self.active);
    }
    /// Ask the active configuration what a zoom step means and apply its answer.
    /// Undo or redo one step on the active model, then re-derive the modified mark.
    pub(crate) fn undo_in_model(&mut self, undo: bool) {
        let Some(doc) = self.state.get_mut(self.active).and_then(|state| state.editor.as_mut())
        else {
            return;
        };
        let before = doc.len();
        let moved = if undo { doc.undo() } else { doc.redo() };
        if std::env::var_os("JUST_OPEN_DIRTY_TRACE").is_some() {
            eprintln!("[undo] undo={undo} moved={moved} len {before} -> {}", doc.len());
        }
        if moved {
            self.recompute_dirty(self.active);
        }
    }

    pub(crate) fn zoom(&mut self, action: configure::Action) {
        let index = self.resolved_config();
        let values = self.config_values.get(index).cloned().unwrap_or_default();
        let Some(change) = CONFIGURES[index].act(action, &values) else {
            self.notice_info("当前配置没有可调的缩放".to_owned());
            return;
        };
        if let Some(entry) = self.config_values.get_mut(index) {
            entry.insert(change.key, change.value);
        }
        self.render = None;
        self.notice_info(format!("{} = {}", change.key, change.value));
    }
}
#[cfg(test)]
mod indent_tests {
    use super::indented;

    #[test]
    fn a_tab_adds_one_level_and_back_tab_removes_the_one_it_finds() {
        assert_eq!(indented("fn main() {}", 1).as_deref(), Some("    fn main() {}"));
        assert_eq!(indented("    fn main() {}", -1).as_deref(), Some("fn main() {}"));
        assert_eq!(indented("\tfn main() {}", -1).as_deref(), Some("fn main() {}"));
        // Nothing to remove: no edit at all, rather than a no-op that still marks the tab.
        assert_eq!(indented("fn main() {}", -1), None);
    }
}
