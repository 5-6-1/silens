//! Which side a Markdown document is on: 语法 (the source) or 已编排 (the rendered page).
//!
//! The side itself is not new — it is `Mode`, the same field every other configuration uses, so a
//! Markdown tab is on the rendered side exactly when its resolved configuration is the Markdown
//! renderer. What this module owns is the *name* of that choice, because the reader sees it as a
//! word on the status strip and a pair of rows in the menu, and both must read the same source.

use crate::*;

/// What the link dialog is asking: the words the link shows, and where it points.
///
/// The words start as the selection, which is why the dialog has a field for them at all — Notepad
/// does the same, and a reader who runs `Ctrl+K` on nothing needs somewhere to type.
#[derive(Clone, Debug, Default)]
pub(crate) struct LinkAsk {
    pub(crate) text: String,
    pub(crate) url: String,
}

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

    /// Whether the configuration in force is Markdown itself.
    ///
    /// The formatting bar and its chords belong to the Markdown configuration, not to a file
    /// written with a `.md` suffix: a `.md` opened under 默认 is an ordinary text file and must
    /// not offer Markdown commands, while a `.md` opened under Markdown must offer them even
    /// while it shows its rendered side.
    pub(crate) fn is_markdown_config(&self) -> bool {
        CONFIGURES[self.resolved_config()].name() == "Markdown"
    }

    /// Whether a formatting command may touch the active document: it needs the Markdown
    /// configuration and a text buffer to rewrite, and the rendered page is a legitimate place to
    /// ask from (the page and the source are two sides of one document).
    pub(crate) fn can_format(&self) -> bool {
        self.is_markdown_config()
            && self.state.get(self.active).is_some_and(|state| state.edit.editor.is_some())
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
        // Formatting rewrites the source but leaves the reader where they are: the bar belongs to
        // the configuration, and a command that also threw the reader to the other side (and so
        // took the bar away) would make a second command impossible.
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

    /// Take Notepad's three formatting chords when a Markdown source is on screen.
    ///
    /// A key pressed on the rendered page is not thrown away: the page shows the buffer, so typing
    /// means editing it. The character lands at the caret and the window steps to 语法, where the
    /// caret is drawn. Editing in place on the page needs the viewer's input split from its
    /// painting, which is the next slice.
    pub(crate) fn markdown_typed(&mut self, ctx: &egui::Context) -> bool {
        if !self.markdown_rendered() {
            return false;
        }
        let typed: String = ctx.input(|input| {
            input
                .events
                .iter()
                .filter_map(|event| match event {
                    egui::Event::Text(text) => Some(text.as_str()),
                    _ => None,
                })
                .collect()
        });

        if typed.is_empty() {
            return false;
        }
        let index = self.active;
        let Some(state) = self.state.get_mut(index) else {
            return false;
        };
        let Some(doc) = state.edit.editor.as_mut() else {
            return false;
        };
        let at = crate::app::helix::helix_state::caret(ctx, doc);
        doc.session(true);
        doc.replace_range(at, at, &typed);
        doc.session(false);
        doc.move_caret(at + typed.len(), false);
        state.edit.dirty = true;
        // The character has been used: leaving it in the queue made the key table insert it a
        // second time in the same frame, so one press typed two.
        ctx.input_mut(|input| input.events.retain(|event| !matches!(event, egui::Event::Text(_))));
        self.set_markdown_side(false);
        self.focus_editor = true;
        true
    }

    ///
    /// Returns `true` when a chord fired, so the caller stops and the same press cannot also open
    /// the sidebar (Ctrl+B) or a dialog. Ctrl+K waits for the link dialog and is deliberately not
    /// listed yet.
    pub(crate) fn markdown_chords(&mut self, ctx: &egui::Context) -> bool {
        use crate::app::edit::markdown_format::Format;
        if !self.is_markdown_config() {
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
        // Same rule as a formatting command: a link written from the rendered page edits the
        // source, so the source is what the reader is shown.
        if self.markdown_rendered() {
            self.set_markdown_side(false);
        }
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
    /// through `markdown_format::apply`, which opens its own editor session.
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

    /// A click on the editable page names a source byte: put the caret there and show the source.
    ///
    /// The page and the source are two views of one document, so the caret is written where the
    /// selection lives — `helix_state` when the key map is Helix's, the buffer otherwise — and the
    /// tab then flips to the side that can be typed in.
    pub(crate) fn markdown_tapped(&mut self, ctx: &egui::Context, at: usize) {
        // A tap meant nothing before the page had a buffer to point into: build it first, then
        // the byte the reader clicked has somewhere to land.
        self.ensure_buffer();
        if !self.is_markdown() {
            return;
        }
        let index = self.active;
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        let Some(doc) = state.edit.editor.as_mut() else {
            return;
        };
        let at = at.min(doc.len());
        if crate::app::helix::Mode::Normal == crate::app::helix_run::current_mode(ctx) {
            // The helix selection is the truth the band and the block are drawn from; the buffer's
            // caret is only its mirror, so both are written and the mirror is written last.
            crate::app::helix::helix_state::place_caret(ctx, doc, at);
        } else {
            doc.move_caret(at, false);
        }
        self.set_markdown_side(false);
        self.focus_editor = true;
    }
}
