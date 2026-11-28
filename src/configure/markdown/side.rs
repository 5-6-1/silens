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
    /// When the card went up. The click that opened it is still in the frame's input while the
    /// card first draws, and without this grace that same click reads as a click outside and
    /// closes the dialog in the frame it appeared.
    pub(crate) opened: f64,
}

/// Where the dialog keeps what the reader has typed.
///
/// It lives in the context's temporary store rather than on `App`: the shell must not own a
/// configuration's dialog, and a configuration has no place of its own to keep it between frames.
fn ask_id() -> egui::Id {
    egui::Id::unique("markdown/link-ask")
}

/// Where the dialog sits: the middle of the window, offset so the card hangs around the centre.
fn centre(ctx: &egui::Context) -> egui::Pos2 {
    let screen = ctx.content_rect();
    egui::pos2(screen.center().x - 190.0, screen.center().y - 100.0)
}

/// What the reader has typed so far, if the dialog is open.
pub(crate) fn ask(ctx: &egui::Context) -> Option<LinkAsk> {
    ctx.data(|data| data.get_temp::<LinkAsk>(ask_id()))
}

/// Open, update, or (`None`) close the dialog.
pub(crate) fn set_ask(ctx: &egui::Context, ask: Option<LinkAsk>) {
    if let Some(mut ask) = ask {
        // The first call stamps when the card went up; the per-frame updates keep that stamp.
        if ask.opened == 0.0 {
            ask.opened = ctx.input(|input| input.time);
        }
        ctx.data_mut(|data| data.insert_temp::<LinkAsk>(ask_id(), ask));
    } else {
        ctx.data_mut(|data| data.remove_temp::<LinkAsk>(ask_id()));
    }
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
    /// The command edits the buffer inside one editor session (`format_selection::apply`), so one
    /// `u` takes back the markers and the inserted text together — the same rule `ms` and `>`
    /// follow.
    pub(crate) fn format_selection(&mut self, format: crate::configure::markdown::format::Format) {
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
        if crate::configure::markdown::format::apply(doc, format, None) {
            state.edit.dirty = true;
            self.focus_editor = true;
        }
    }

    /// The three table buttons: a row, a column, an alignment — all for the caret's own cell.
    pub(crate) fn table_command(&mut self, format: crate::configure::markdown::format::Format) {
        let index = self.active;
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        let Some(doc) = state.edit.editor.as_mut() else {
            return;
        };
        // `apply` takes the rows/columns from the caret, so the caret has to be where the reader
        // clicked; the page put it there before asking.
        if crate::configure::markdown::format::apply(doc, format, None) {
            state.edit.dirty = true;
        }
    }

    /// Replace `span` of the active Markdown buffer with `text`: one block session, one undo step.
    ///
    /// This is the page's only way into the document. It refuses anything it cannot do exactly —
    /// a range past the end, an inverted range, or text that is already there — because a click
    /// in and out of a block must not make the tab dirty or spend an undo step.
    pub(crate) fn edit_span(&mut self, span: std::ops::Range<usize>, text: &str) {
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
        if span.start > span.end || span.end > doc.len() {
            return;
        }
        if doc.slice(span.start, span.end) == text {
            return;
        }
        doc.session(true);
        doc.replace_range(span.start, span.end, text);
        // The caret belongs to the editor, and an edit made from the page is still an edit the
        // reader watches: leave it after what was just written, not at the far end of the old
        // selection.
        let head = span.start + text.len();
        doc.move_caret(head, false);
        doc.session(false);
        state.edit.dirty = true;
    }

    /// Flip the task box of the item whose line holds `at`.
    ///
    /// The box is one character in the source and one undo step, so a page whose boxes are
    /// clickable behaves like a page whose text is: what is drawn is what is stored.
    pub(crate) fn toggle_task(&mut self, at: usize) {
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
        if super::task::toggle(doc, at) {
            state.edit.dirty = true;
        }
    }

    /// Take the formatting chords while the Markdown configuration is in force.
    ///
    /// Returns `true` when a chord fired, so the caller stops and the same press cannot also open
    /// the sidebar (Ctrl+B). Ctrl+K waits for the link dialog and is listed last so a dialog that
    /// opens this frame does not also read the next key.
    pub(crate) fn format_chords(&mut self, ctx: &egui::Context) -> bool {
        use crate::configure::markdown::format::Format;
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
                self.format_selection(Format::Strike);
                return true;
            }
            return false;
        }
        let mut taken = false;
        for (key, format) in [(egui::Key::B, Format::Bold), (egui::Key::I, Format::Italic)] {
            if ctx.input(|input| input.key_pressed(key)) {
                self.format_selection(format);
                taken = true;
            }
        }
        if !taken && ctx.input(|input| input.key_pressed(egui::Key::E)) {
            self.format_selection(Format::Code);
            taken = true;
        }
        // Ctrl+K asks instead of inserting an empty link: the address is the one thing the source
        // cannot supply.
        if !taken && ctx.input(|input| input.key_pressed(egui::Key::K)) {
            self.open_link_dialog(ctx);
            taken = true;
        }
        taken
    }

    /// Ask for a link's address (and, when nothing is selected, its words).
    pub(crate) fn open_link_dialog(&mut self, ctx: &egui::Context) {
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
        set_ask(ctx, Some(LinkAsk { text: selection, url: String::new(), opened: 0.0 }));
    }

    /// Draw the link dialog and answer what the reader asked for.
    ///
    /// Returns the words and the address when 插入 was pressed; the caller writes them, because
    /// only it can reach the document. The dialog itself keeps no state of its own.
    pub(crate) fn link_modal(ctx: &egui::Context) -> Option<(String, String)> {
        let mut ask = ask(ctx)?;
        let title = egui::RichText::new("链接").size(15.0);
        let mut insert = false;
        let mut cancel = false;
        // A card of our own rather than `egui::Modal`: the modal opens in a new layer that does not
        // take the focus the dialog hands out, so the reader's first keystroke went to the body.
        let area = egui::Area::new(egui::Id::unique("link-modal"))
            .order(egui::Order::Foreground)
            .fixed_pos(centre(ctx));
        let response = area.show(ctx, |ui| {
            // Read the key before any widget can consume it: a single-line field swallows Enter.
            let enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
            let card = egui::Frame::new()
                .fill(theme::surface(theme::Surface::High))
                .stroke(egui::Stroke::new(1.0, theme::border()))
                .corner_radius(theme::radius_md())
                .inner_margin(10.0);
            card.show(ui, |ui| {
                ui.set_min_width(360.0);
                ui.label(title);
                ui.add_space(6.0);
                ui.label(egui::RichText::new("显示文本").size(12.0).color(theme::text2()));
                ui.add(egui::TextEdit::singleline(&mut ask.text).desired_width(f32::INFINITY));
                ui.add_space(4.0);
                ui.label(egui::RichText::new("地址").size(12.0).color(theme::text2()));
                let url = egui::TextEdit::singleline(&mut ask.url)
                    .hint_text("链接到现有网页")
                    .desired_width(f32::INFINITY);
                let url = ui.add(url);
                // The card is the only thing on screen that wants the keyboard while it is up.
                if !url.has_focus() && !url.lost_focus() {
                    url.request_focus();
                }
                if enter && !ask.url.trim().is_empty() {
                    insert = true;
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    // 插入 stays disabled while the address is empty, the way Notepad's does.
                    if ui
                        .add_enabled(!ask.url.trim().is_empty(), egui::Button::new("插入"))
                        .clicked()
                    {
                        insert = true;
                    }
                    if ui.button("取消").clicked() {
                        cancel = true;
                    }
                });
            });
        });

        if insert && !ask.url.trim().is_empty() {
            set_ask(ctx, None);
            return Some((ask.text, ask.url));
        }
        let escape = ctx.input(|input| input.key_pressed(egui::Key::Escape));
        let now = ctx.input(|input| input.time);
        let clicked_outside = now > ask.opened + 0.1
            && ctx.input(|input| input.pointer.any_click())
            && !response.response.contains_pointer();
        if cancel || escape || clicked_outside {
            set_ask(ctx, None);
            return None;
        }
        set_ask(ctx, Some(ask));
        None
    }

    /// Write `[text](url)` over the selection through the formatting layer.
    pub(crate) fn apply_link(&mut self, ask: &LinkAsk) {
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
        if crate::configure::markdown::format::apply_link(doc, &ask.text, &ask.url) {
            state.edit.dirty = true;
            self.focus_editor = true;
        }
    }
}

/// The link dialog, as the trait sees it: drawn here, answered by whoever has the document.
pub(crate) fn modal(ctx: &egui::Context) -> Option<(String, String)> {
    App::link_modal(ctx)
}
