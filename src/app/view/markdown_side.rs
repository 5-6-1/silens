//! The Markdown configuration's commands: formatting, the link dialog, and which document it owns.
//!
//! There is one Markdown side, not two: the configuration renders and edits the same document, so
//! everything here reads and writes the buffer. The page is a projection of those bytes, never a
//! second copy of them — a click edits the buffer, and the next frame redraws from it.

use crate::*;

/// What the link dialog is asking: the words the link shows, and where it points.
///
/// The words start as the selection, which is why the dialog has a field for them at all — a reader
/// who runs `Ctrl+K` on nothing needs somewhere to type.
#[derive(Clone, Debug, Default)]
pub(crate) struct LinkAsk {
    pub(crate) text: String,
    pub(crate) url: String,
}

impl App {
    /// Whether a suffix this document could be rendered from is the Markdown renderer's.
    ///
    /// Not "is the resolved configuration Markdown": a `.md` file opens on 默认 until the reader
    /// picks Markdown, so the pair of sides only exists when the renderer claims the suffix (or the
    /// reader pointed another suffix at it by hand).
    pub(crate) fn is_markdown(&self) -> bool {
        if CONFIGURES[self.resolved_config()].name() == "Markdown" {
            return true;
        }
        let suffix = self.active_suffix();
        CONFIGURES
            .iter()
            .any(|configure| configure.name() == "Markdown" && configure.admits(suffix.as_deref()))
    }

    /// Whether the configuration in force is Markdown itself.
    ///
    /// The formatting bar and its chords belong to the Markdown configuration, not to a file
    /// written with a `.md` suffix: a `.md` opened under 默认 is an ordinary text file and must
    /// not offer Markdown commands, while a `.md` opened under Markdown must offer them.
    pub(crate) fn is_markdown_config(&self) -> bool {
        CONFIGURES[self.resolved_config()].name() == "Markdown"
    }

    /// Whether a formatting command may touch the active document: it needs the Markdown
    /// configuration and a buffer to rewrite.
    pub(crate) fn can_format(&self) -> bool {
        self.is_markdown_config()
            && self.state.get(self.active).is_some_and(|state| state.edit.editor.is_some())
    }

    /// Run one formatting command on the active Markdown source.
    ///
    /// The command edits the buffer inside one editor session (`markdown_format::apply`), so one
    /// `u` takes back the markers and the inserted text together — the same rule `ms` and `>`
    /// follow.
    pub(crate) fn markdown_format(&mut self, format: crate::app::edit::markdown_format::Format) {
        if !self.can_format() {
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

    /// Take the formatting chords while the Markdown configuration is in force.
    /// Flip the task box of the item whose line starts at `at`.
    ///
    /// The page reports a click on the box; the write happens here, on the buffer, inside one undo
    /// step, and the page redraws from the new bytes like it does after any other edit.
    pub(crate) fn toggle_task(&mut self, at: usize) {
        let index = self.active;
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        let Some(doc) = state.edit.editor.as_mut() else {
            return;
        };
        if crate::app::edit::markdown_task::toggle(doc, at) {
            state.edit.dirty = true;
        }
    }

    /// Take the formatting chords while the Markdown configuration is in force.
    ///
    /// Returns `true` when a chord fired, so the caller stops and the same press cannot also open
    /// the sidebar (Ctrl+B). Ctrl+K waits for the link dialog and is listed last so a dialog that
    /// opens this frame does not also read the next key.
    pub(crate) fn markdown_chords(&mut self, ctx: &egui::Context) -> bool {
        use crate::app::edit::markdown_format::Format;
        if !self.is_markdown_config() {
            return false;
        }
        let command = ctx.input(|input| input.modifiers.command);
        let shift = ctx.input(|input| input.modifiers.shift);
        if !command {
            return false;
        }
        if shift {
            // Ctrl+Shift+X strikes the selection through.
            if ctx.input(|input| input.key_pressed(egui::Key::X)) {
                self.markdown_format(Format::Strike);
                return true;
            }
            return false;
        }
        let mut taken = false;
        for (key, format) in [(egui::Key::B, Format::Bold), (egui::Key::I, Format::Italic)] {
            if ctx.input(|input| input.key_pressed(key)) {
                self.markdown_format(format);
                taken = true;
            }
        }
        if !taken && ctx.input(|input| input.key_pressed(egui::Key::E)) {
            self.markdown_format(Format::Code);
            taken = true;
        }
        // Ctrl+K asks instead of inserting an empty link: the address is the one thing the source
        // cannot supply.
        if !taken && ctx.input(|input| input.key_pressed(egui::Key::K)) {
            self.open_link_dialog();
            taken = true;
        }
        taken
    }

    /// Ask for a link's address (and, when nothing is selected, its words).
    pub(crate) fn open_link_dialog(&mut self) {
        if !self.editable() || !self.is_markdown() {
            return;
        }
        let selection = self
            .state
            .get(self.active)
            .and_then(|state| state.edit.editor.as_ref())
            .and_then(|doc| doc.selection())
            .map(|(from, to)| {
                self.state[self.active]
                    .edit
                    .editor
                    .as_ref()
                    .map(|doc| doc.slice(from, to))
                    .unwrap_or_default()
            })
            .unwrap_or_default();
        self.linking = Some(LinkAsk { text: selection, url: String::new() });
    }

    /// Draw the link dialog and apply its answer. One command, one undo step: the insertion goes
    /// through `markdown_format::apply_link`, which opens its own editor session.
    pub(crate) fn link_modal(&mut self, ctx: &egui::Context) {
        let Some(mut ask) = self.linking.clone() else {
            return;
        };
        let title = egui::RichText::new("链接").size(15.0);
        let mut insert = false;
        let mut cancel = false;
        let response = egui::Modal::new(egui::Id::unique("link-modal")).show(ctx, |ui| {
            ui.set_min_width(360.0);
            ui.label(title);
            ui.add_space(6.0);
            ui.label(egui::RichText::new("显示文本").size(12.0).color(theme::text2()));
            ui.add(egui::TextEdit::singleline(&mut ask.text).desired_width(f32::INFINITY));
            ui.add_space(4.0);
            ui.label(egui::RichText::new("地址").size(12.0).color(theme::text2()));
            let url = ui.add(
                egui::TextEdit::singleline(&mut ask.url)
                    .hint_text("链接到现有网页")
                    .desired_width(f32::INFINITY),
            );
            if url.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                insert = true;
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                // 插入 stays disabled while the address is empty, the way Notepad's does.
                if ui.add_enabled(!ask.url.trim().is_empty(), egui::Button::new("插入")).clicked()
                {
                    insert = true;
                }
                if ui.button("取消").clicked() {
                    cancel = true;
                }
            });
        });
        if insert && !ask.url.trim().is_empty() {
            self.apply_link(&ask);
            self.linking = None;
            return;
        }
        if cancel || response.should_close() {
            self.linking = None;
            return;
        }
        self.linking = Some(ask);
    }

    /// Write `[text](url)` over the selection through the formatting layer.
    fn apply_link(&mut self, ask: &LinkAsk) {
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
        if crate::app::edit::markdown_format::apply_link(doc, &ask.text, &ask.url) {
            state.edit.dirty = true;
            self.focus_editor = true;
        }
    }
}
