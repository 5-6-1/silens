//! Commands, the keyboard map, and the mode helpers.

use crate::*;

use crate::configure::Aspect;

impl App {
    pub(crate) fn apply(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::NewFile => self.new_untitled(),
            Action::Rename => {
                if self.tabs.get(self.active).is_some() {
                    self.begin_rename(self.active);
                    self.notice_info(i18n::t("rename-hint"));
                }
            }
            Action::OpenFile => {
                if let Some(path) = crate::app::ui::file_dialog::pick_file() {
                    self.open(path);
                }
            }
            Action::OpenRecent(index) => {
                if let Some(path) = self.recent_menu.get(index) {
                    let path = std::path::PathBuf::from(path);
                    self.open(path);
                }
            }
            Action::OpenFolder => {
                if let Some(path) = crate::app::ui::file_dialog::pick_folder() {
                    self.open(path);
                }
            }
            Action::OpenSettings => self.open_settings(),
            Action::ReloadSettings | Action::RestoreDefaultSettings => self.settings_action(action),
            // Nothing in a read-only document can change, so there is nothing to save either.
            // `run` is the menu's door into the same intent `--cmd save` and the MCP adapter use,
            // so both show the same message (a failed save used to say `ok saved` remotely).
            Action::Save if self.editable() => {
                self.run(super::op::Op::Save);
            }
            Action::SaveAs if self.editable() => self.save_as(),
            Action::Save | Action::SaveAs => self.notice_info(i18n::t("notice-read-only-view")),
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
            // A list of candidates belongs to typing. Stepping through history is not
            // typing, so the frame that undoes must not offer one — otherwise space then
            // Ctrl+Z popped a word list out of nowhere, right in the middle of a string.
            Action::Undo => self.undo_in_model(true),
            Action::Redo => self.undo_in_model(false),
            Action::SelectAll => self.send_shortcut(ctx, egui::Key::A),
            // The clipboard items come from the right-click menu; the keyboard reaches the same
            // code by turning Ctrl+C/X into an event, so this writes the selection out directly.
            Action::Copy => self.copy_selection(ctx, false),
            Action::Cut => self.copy_selection(ctx, true),
            Action::Paste => self.paste_from_clipboard(),
            Action::FoldBlock => self.fold_at_caret(),
            Action::UnfoldAll => self.unfold_all(),
            Action::Wrap => {
                // Wrapping belongs to the window: the toolbar, the view menu and the sheet all
                // flip one value, so the switch cannot mean three different things. Asking for it
                // on also clears the one per-tab exception (a row too long to measure).
                let on = !self.body_wrap();
                if on && let Some(state) = self.state.get_mut(self.active) {
                    state.view.nowrap = false;
                }
                self.settings.wrap = on;
                self.typography_changed = true;
                self.persist();
            }
            Action::Shortcuts => self.show_shortcuts = true,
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
        // A card that asks about unsaved work owns the keyboard until it is answered: it used to
        // ignore every key, so the card could only be answered with the mouse *and* the keys meant
        // for the card were typed into the document behind it.
        if self.pending_keys(ctx) {
            return;
        }
        // A card with a field of its own owns the keyboard until it is answered.
        if self.rename_keys(ctx) {
            return;
        }
        // The palette takes the keyboard on the frame it appears; see `quick_take_typing`.
        self.quick_take_typing(ctx);
        // Render mode still selects text, so the widget stays interactive; the
        // keyboard is what has to stay quiet, otherwise a keystroke would edit a
        // document the reader is only looking at.
        // A text field on the render side — the find bar, the font picker's search box — must
        // still receive typing, so the editing keys are only swallowed when nothing has focus.
        if !matches!(self.mode, Mode::Edit) && !ctx.egui_wants_keyboard_input() {
            let mut swallowed = false;
            ctx.input_mut(|input| {
                let before = input.events.len();
                input.events.retain(|event| {
                    let typed = match event {
                        egui::Event::Text(text) => !text.is_empty(),
                        egui::Event::Paste(_) | egui::Event::Cut => true,
                        egui::Event::Key { key, .. } => matches!(
                            key,
                            egui::Key::Backspace
                                | egui::Key::Delete
                                | egui::Key::Enter
                                | egui::Key::Tab
                        ),
                        _ => false,
                    };
                    !typed
                });
                swallowed = input.events.len() != before;
            });
            // Keys leave no trace on a page that cannot take them, and the reader reads that as
            // "the program is broken". Say which page it is and what to do about it.
            if swallowed && !self.editable() {
                self.say_read_only();
            }
        }
        let command = ctx.input(|input| input.modifiers.command);
        let shift = ctx.input(|input| input.modifiers.shift);
        let pressed = |key| ctx.input(|input| input.key_pressed(key));
        // In helix mode the whole Ctrl row belongs to hx: its keymap is self-contained, and a
        // chord hx does not bind must do nothing rather than fall through to a window shortcut
        // (`C-z` undoing, `C-w` closing a tab, `C-o` opening a file — none of those are hx).
        // Saving, opening and the tabs are reached hx's way: `:w`, `Space f`, `Space b`, `:q`.
        let helix = super::helix_run::enabled(ctx);
        let classic = |key: egui::Key| command && pressed(key) && !helix;
        // Formatting owns its chords while a Markdown source is on screen; the check lives beside
        // the command it runs, so this file stays a table of window shortcuts.
        if self.format_chords(ctx) {
            return;
        }
        // A key the reader bound runs before any built-in shortcut: that is how one takes a key
        // away from its default. The frame ends here so the default cannot fire as well.
        if self.apply_custom_keys(ctx) {
            return;
        }
        if classic(egui::Key::P) {
            self.quick =
                Some(QuickOpen { all: self.known_files(), focus: true, ..QuickOpen::default() });
        }
        // Plain Ctrl+Z is the model's undo, and it does not care whether the document is clean:
        // a saved file still has its history, and hx undoes straight through a save. The old
        // rule swallowed the key whenever nothing was dirty, which is exactly the state a save
        // leaves behind, so undo stopped working at the save point.
        // The event is dropped either way so nothing else can act on the same press.
        if classic(egui::Key::Z) && !shift {
            ctx.input_mut(|input| {
                input.events.retain(|event| {
                    !matches!(event, egui::Event::Key { key: egui::Key::Z, pressed: true, .. })
                });
            });
            self.apply(Action::Undo, ctx);
        }
        // Redo is Ctrl+Shift+Z for anyone coming from an editor that uses it; the
        // editor widget only understands Ctrl+Y by itself.
        if classic(egui::Key::Z) && shift {
            self.apply(Action::Redo, ctx);
        }
        // Redo by the other name editors give it. The viewer no longer answers this key itself,
        // so without the arm here Ctrl+Y would be dead in an editable document.
        if classic(egui::Key::Y) {
            self.apply(Action::Redo, ctx);
        }

        if classic(egui::Key::E) {
            self.toggle_mode();
        }
        // Zoom belongs to the configuration: only it knows what scale means. It is a window
        // chord, not an hx one, so helix mode leaves the row alone.
        if !helix && command && (pressed(egui::Key::Plus) || pressed(egui::Key::Equals)) {
            self.zoom(configure::Action::Zoom(configure::Zoom::In));
        }
        if !helix && command && pressed(egui::Key::Minus) {
            self.zoom(configure::Action::Zoom(configure::Zoom::Out));
        }
        if !helix && command && pressed(egui::Key::Num0) {
            self.zoom(configure::Action::Zoom(configure::Zoom::Reset));
        }
        self.tab_key(ctx);
        if classic(egui::Key::W) {
            self.request_close(self.active);
        }
        // Shift walks the ring backwards. Without it `Ctrl+Shift+Tab` went forward again, which
        // is the one direction a reader who overshot never wants.
        if command && pressed(egui::Key::Tab) {
            if shift {
                self.previous_tab();
            } else {
                self.next_tab();
            }
        }
        if classic(egui::Key::B) && self.sidebar.is_some() {
            self.sidebar_open = !self.sidebar_open;
            self.persist();
        }
        if classic(egui::Key::S) {
            self.save();
        }
        if classic(egui::Key::R) {
            self.apply(Action::Rename, ctx);
        }
        if classic(egui::Key::N) {
            self.new_untitled();
        }
        if classic(egui::Key::O) {
            self.apply(Action::OpenFile, ctx);
        }
        if !helix && pressed(egui::Key::F4) {
            self.goto_open = true;
            self.goto_focus = true;
            self.goto_line.clear();
        }
        if !helix && pressed(egui::Key::F1) {
            self.show_shortcuts = true;
        }
        if classic(egui::Key::F) {
            if self.find.open {
                self.close_find();
            } else {
                self.find.open = true;
                // Ctrl+F is "find", not "find and replace": the second row is a click or Ctrl+H.
                self.find.replace_open = false;
            }
            self.find.focus_query = self.find.open;
        }
        if classic(egui::Key::H) {
            self.find.open = true;
            self.find.replace_open = true;
            self.find.focus_query = true;
        }
        if classic(egui::Key::G) || classic(egui::Key::L) {
            self.goto_open = true;
            self.goto_focus = true;
            self.goto_line.clear();
        }
        self.find_keys(ctx);
        self.folder_keys(ctx);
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
        self.mode = if matches!(wanted, Aspect::Render) { Mode::View } else { Mode::Edit };
        // The mode belongs to the tab: record it there too, or the per-tab restore
        // silently undoes this switch on the next frame.
        let index = self.active;
        if let Some(state) = self.state.get_mut(index) {
            state.file.mode = self.mode;
        }
        self.render = None;
        self.focus_editor = matches!(self.mode, Mode::Edit);
    }

    /// Ask the active configuration what a zoom step means and apply its answer.
    /// Undo or redo one step on the active model, then re-derive the modified mark.
    pub(crate) fn undo_in_model(&mut self, undo: bool) {
        // Set before the model is borrowed: the text surface reads it this same frame and
        // keeps its list shut. Undoing a space inside a string used to open one.
        if let Some(state) = self.state.get_mut(self.active) {
            state.view.complete.suppressed = true;
        }
        let Some(doc) =
            self.state.get_mut(self.active).and_then(|state| state.edit.editor.as_mut())
        else {
            return;
        };
        let before = doc.len();
        let moved = if undo { doc.undo() } else { doc.redo() };
        if std::env::var_os("JUST_OPEN_DIRTY_TRACE").is_some() {
            eprintln!("[undo] undo={undo} moved={moved} len {before} -> {}", doc.len());
        }
        if moved {
            self.note_edit_changed(self.active);
            // Undo hands the buffer back to a state the reader has already seen, so the picture
            // must come with it: an undo is not typing, and nothing about it should wait for
            // 「刷新」. A page that renders marks re-projects on the spot.
            if let Some(render) = self.render.as_mut() {
                render.refreshed();
            }
        }
    }

    pub(crate) fn zoom(&mut self, action: configure::Action) {
        let index = self.resolved_config();
        let values = self.config_values.get(index).cloned().unwrap_or_default();
        let Some(change) = CONFIGURES[index].act(action, &values) else {
            self.notice_info(i18n::t("notice-no-zoom"));
            return;
        };
        self.set_parameter(change.key, change.value);
        self.render = None;
        self.notice_info(format!("{} = {}", change.key, change.value));
    }
}
