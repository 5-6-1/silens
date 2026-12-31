//! Which input target owns the keyboard, and the document target's key table.
//!
//! The window used to decide by peeking at egui focus and mode in several places. Now one explicit
//! target is chosen per frame: the pending unsaved-changes card, the inline tab-rename field, the
//! palette, the settings page, or the document. The chosen target handles its keys and the rest of
//! the shell stays out of the way.

use crate::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KeyTarget {
    Pending,
    Rename,
    Quick,
    Settings,
    Document,
}

impl KeyTarget {
    /// The target for this frame. Higher layers are checked first: an unanswered card sits
    /// above everything, then the rename field, the palette, settings, then the document.
    pub(crate) fn current(app: &App) -> Self {
        if app.pending.is_some() {
            Self::Pending
        } else if app.renaming.is_some() {
            Self::Rename
        } else if app.quick.is_some() {
            Self::Quick
        } else if app.settings_page.open {
            Self::Settings
        } else {
            Self::Document
        }
    }
}

impl App {
    /// The single window-level key entry. One snapshot of the frame's input facts is captured
    /// here; language-service handlers claim their keys first (popup, rename, snippets,
    /// shortcuts) and swallow what they consumed, then the shell's active [`KeyTarget`] sees
    /// what remains. No caller outside this function orders those two domains itself.
    pub(crate) fn handle_window_keys(&mut self, ctx: &egui::Context) {
        let input = crate::configure::input_facts::InputFacts::capture(ctx);
        crate::lsp::ui::handle_keys(self, ctx, &input);
        self.handle_keys(ctx);
    }

    pub(crate) fn handle_keys(&mut self, ctx: &egui::Context) {
        match KeyTarget::current(self) {
            KeyTarget::Pending => {
                let _ = self.pending_keys(ctx);
            }
            // The inline tab field is an egui widget and consumes its own keys while drawing.
            KeyTarget::Rename => {}
            KeyTarget::Quick => self.quick_take_typing(ctx),
            KeyTarget::Settings => self.settings_keys(ctx),
            KeyTarget::Document => self.document_keys(ctx),
        }
    }

    /// Settings owns only Save as a window chord. Copy, text editing and the floating lists keep
    /// their keys; the page commits any focused field and runs the save after drawing the frame.
    fn settings_keys(&mut self, ctx: &egui::Context) {
        super::settings_shortcut::capture(
            &mut self.settings_page.shortcut,
            &mut self.settings_page.draft,
            ctx,
        );
        if self.settings_page.shortcut.active() {
            return;
        }
        if super::settings_controls::save_pressed(ctx) {
            self.settings_page.save_requested = true;
        }
    }

    /// Keys for the document and the window around it. Only the document target reaches this
    /// table; a card, the palette and the settings page have already taken the frame.
    fn document_keys(&mut self, ctx: &egui::Context) {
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
        let helix = self.session().is_some_and(super::helix_run::enabled);
        let classic = |key: egui::Key| command && pressed(key) && !helix;
        // A key the reader bound runs before any built-in shortcut: that is how one takes a key
        // away from its default. Drop replaced defaults before either path reads the events.
        self.suppress_overridden_defaults(ctx);
        if self.apply_custom_keys(ctx) {
            return;
        }
        // Formatting owns its chords while a Markdown source is on screen; the check lives beside
        // the command it runs, so this file stays a table of window shortcuts.
        if self.format_chords(ctx) {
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

    /// Take the Markdown formatting chords and run their commands on the active buffer.
    ///
    /// Returns `true` when a chord fired, so the caller stops and the same press cannot also open
    /// the sidebar (Ctrl+B). The renderer only names what was pressed; running it is the shell's.
    pub(crate) fn format_chords(&mut self, ctx: &egui::Context) -> bool {
        self.ensure_instance();
        let editable = self.editable();
        let index = self.active;
        let Some(state) = self.state.get_mut(index) else {
            return false;
        };
        let selection = state
            .edit
            .editor
            .as_ref()
            .and_then(|doc| doc.selection().map(|(from, to)| doc.slice(from, to)))
            .unwrap_or_default();
        let Some(instance) = state.instance.as_mut() else {
            return false;
        };
        let Some(commands) = instance.render.take_chords(ctx, &selection, editable) else {
            return false;
        };
        for command in commands {
            self.run_command(command);
        }
        true
    }
}

#[cfg(test)]
#[path = "keyboard_tests.rs"]
mod keyboard_tests;
