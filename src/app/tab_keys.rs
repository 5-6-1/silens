//! Tab as an editing key: indentation in an editor, and nothing at all in a view.

use crate::app::indent::indented;
use crate::configure::Mode;

impl crate::App {
    /// Tab in the text surface: indent the caret's line, or swallow the key in a view.
    pub(crate) fn tab_key(&mut self, ctx: &egui::Context) {
        let command = ctx.input(|input| input.modifiers.command);
        if command || !ctx.input(|input| input.key_pressed(egui::Key::Tab)) {
            return;
        }
        // egui walks the widget tree on Tab *before* any application code runs, and the first
        // widget that wants focus takes it. A focused widget makes `wants_keyboard_input` true, the
        // surface then stops reading keys — arrows and typing alike — and the reader had to click
        // back into the text before anything worked again. Cancelling the walk here, before a
        // widget has run this frame, is the only place early enough to stop it.
        ctx.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
        // The completion list takes the key out of this frame's events itself (`complete_keys`), but
        // that happens later, inside the body: without the guard here the line was indented *and*
        // the candidate was taken, which put the word in the wrong place.
        let completing = self.state.get(self.active).is_some_and(|state| state.view.complete.open);
        match self.mode {
            Mode::Edit if !completing => self.indent_selection(1),
            // A view has nothing to indent, and nothing past this point may see the key.
            Mode::View => ctx.input_mut(|input| {
                input
                    .events
                    .retain(|event| !matches!(event, egui::Event::Key { key: egui::Key::Tab, .. }))
            }),
            _ => {}
        }
    }

    /// Tab / Shift+Tab on the caret's line, the way a text editor behaves.
    ///
    /// The model is the document, so the indentation is inserted *there*; the old version edited
    /// the loaded window, and the change was silently discarded on the next model rebuild.
    pub(crate) fn indent_selection(&mut self, direction: i32) {
        let Some(doc) =
            self.state.get_mut(self.active).and_then(|state| state.edit.editor.as_mut())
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
}
