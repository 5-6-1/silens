//! What each [`Action`] does — file, edit, view and menu commands — plus the mode toggle, model
//! undo/redo and configuration zoom.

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
            Action::ReloadSettings | Action::RestoreDefaultSettings | Action::RepairSettings => {
                self.settings_action(action)
            }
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
            // The model is the document and owns its history. Undo also isn't typing, so it
            // must not offer a completion list (space then Ctrl+Z popped one out of nowhere).
            Action::Undo => self.undo_in_model(true),
            Action::Redo => self.undo_in_model(false),
            Action::SelectAll => self.send_shortcut(ctx, egui::Key::A),
            // The clipboard items come from the right-click menu; the keyboard reaches the same
            // code by turning Ctrl+C/X into an event, so this writes the selection out directly.
            Action::Copy => self.copy_selection(ctx, false),
            Action::CopyPath => {
                self.copy_file_path(ctx, self.active);
            }
            Action::Cut => self.copy_selection(ctx, true),
            Action::Paste => self.paste_from_clipboard(),
            Action::FoldBlock => self.fold_at_caret(),
            Action::Fold(op) => self.fold_op(op),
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
                self.settings.save_view();
            }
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
            Action::LspDefinition
            | Action::LspDeclaration
            | Action::LspTypeDefinition
            | Action::LspImplementation
            | Action::LspReferences
            | Action::LspRename
            | Action::LspCodeActions
            | Action::LspFormat => crate::app::ui::lsp::invoke_context(self, action),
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
        self.mode = if matches!(wanted, Aspect::Render) { Mode::View } else { Mode::Edit };
        // The mode belongs to the tab: record it there too, or the per-tab restore
        // silently undoes this switch on the next frame.
        let index = self.active;
        if let Some(state) = self.state.get_mut(index) {
            state.file.mode = self.mode;
        }
        self.release_instance(index);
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
        match crate::lsp::workspace_edit::step_history(self, undo) {
            crate::lsp::workspace_edit::HistoryResult::NotApplicable => {}
            crate::lsp::workspace_edit::HistoryResult::Applied => {
                if let Some(render) = self.instance_mut() {
                    render.refreshed();
                }
                return;
            }
            crate::lsp::workspace_edit::HistoryResult::Blocked(message) => {
                self.lsp.say(message, true);
                return;
            }
        }
        let Some(doc) =
            self.state.get_mut(self.active).and_then(|state| state.edit.editor.as_mut())
        else {
            return;
        };
        let before = doc.len();
        let moved = if undo { doc.undo() } else { doc.redo() };
        if std::env::var_os("SILENS_DIRTY_TRACE").is_some() {
            eprintln!("[undo] undo={undo} moved={moved} len {before} -> {}", doc.len());
        }
        if moved {
            self.note_edit_changed(self.active);
            // Undo hands the buffer back to a state the reader has already seen, so the picture
            // must come with it: an undo is not typing, and nothing about it should wait for
            // 「刷新」. A page that renders marks re-projects on the spot.
            if let Some(render) = self.instance_mut() {
                render.refreshed();
            }
        }
    }

    pub(crate) fn zoom(&mut self, action: configure::Action) {
        let index = self.resolved_config();
        let values = self.effective_parameters(self.active);
        let Some(change) = configure(index).act(action, &values) else {
            self.notice_info(i18n::t("notice-no-zoom"));
            return;
        };
        let Some(value) = change.value.as_number() else {
            self.notice_info(i18n::t("notice-no-zoom"));
            return;
        };
        self.set_parameter(change.key, value);
        self.refresh_instance();
        self.notice_info(format!("{} = {}", change.key, change.value.saved_text()));
    }
}
