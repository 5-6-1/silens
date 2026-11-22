//! Which side a Markdown document is on: 语法 (the source) or 已编排 (the rendered page).
//!
//! The side itself is not new — it is `Mode`, the same field every other configuration uses, so a
//! Markdown tab is on the rendered side exactly when its resolved configuration is the Markdown
//! renderer. What this module owns is the *name* of that choice, because the reader sees it as a
//! word on the status strip and a pair of rows in the menu, and both must read the same source.

use crate::*;

impl App {
    /// Whether the active document is a Markdown page, i.e. whether the pair of sides means
    /// 语法 / 已编排 for it at all.
    ///
    /// Not "is the resolved configuration Markdown": a `.md` file opens on the edit side (its
    /// source), so the resolved name is 默认 until the reader asks for the page. What makes the
    /// pair meaningful is that the Markdown renderer *claims* this suffix, plus the case where the
    /// reader pointed another suffix at it by hand.
    pub(crate) fn is_markdown(&self) -> bool {
        if CONFIGURES[self.resolved_config()].name() == "Markdown" {
            return true;
        }
        let suffix = self.active_suffix();
        CONFIGURES
            .iter()
            .any(|configure| configure.name() == "Markdown" && configure.admits(suffix.as_deref()))
    }

    /// Whether the active Markdown document is showing its rendered page.
    pub(crate) fn markdown_rendered(&self) -> bool {
        self.is_markdown() && matches!(self.mode, Mode::View)
    }

    /// The word the status strip shows: `None` when this document has no Markdown sides.
    ///
    /// The renderer's own name for that state is what Notepad prints (`Aa 已编排格式`); the source
    /// side is called 语法, the tutorial's word for the raw Markdown.
    pub(crate) fn markdown_pill(&self) -> Option<&'static str> {
        if !self.is_markdown() {
            return None;
        }
        Some(if self.markdown_rendered() { "Aa 已编排格式" } else { "Aa 语法" })
    }

    /// Move a Markdown document to one of its sides. Switching to 语法 leaves the caret in the
    /// text; switching to 已编排 drops the renderer's cached page so it is built from the file as
    /// it is now, not as it was when the reader last looked.
    pub(crate) fn set_markdown_side(&mut self, rendered: bool) {
        if !self.is_markdown() || rendered == self.markdown_rendered() {
            return;
        }
        self.toggle_mode();
    }

    /// Run one formatting command on the active Markdown source.
    ///
    /// The command edits the buffer inside one editor session (`markdown_format::apply`), so one
    /// `u` takes back the markers and the inserted text together — the same rule `ms` and `>`
    /// follow.
    pub(crate) fn markdown_format(&mut self, format: crate::app::edit::markdown_format::Format) {
        if !self.editable() {
            return;
        }
        let index = self.active;
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        let Some(doc) = state.edit.editor.as_mut() else {
            return;
        };
        if crate::app::edit::markdown_format::apply(doc, format, None) {
            state.edit.dirty = true;
            self.focus_editor = true;
        }
    }

    /// Take Notepad's three formatting chords when a Markdown source is on screen.
    ///
    /// Returns `true` when a chord fired, so the caller stops and the same press cannot also open
    /// the sidebar (Ctrl+B) or a dialog. Ctrl+K waits for the link dialog and is deliberately not
    /// listed yet.
    pub(crate) fn markdown_chords(&mut self, ctx: &egui::Context) -> bool {
        use crate::app::edit::markdown_format::Format;
        if self.mode != crate::Mode::Edit || !self.is_markdown() {
            return false;
        }
        let command = ctx.input(|input| input.modifiers.command);
        let shift = ctx.input(|input| input.modifiers.shift);
        if !command || shift {
            return false;
        }
        let mut taken = false;
        for (key, format) in [(egui::Key::B, Format::Bold), (egui::Key::I, Format::Italic)] {
            if ctx.input(|input| input.key_pressed(key)) {
                self.markdown_format(format);
                taken = true;
            }
        }
        taken
    }
}
