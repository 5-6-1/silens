//! The shell's side of the configured body: pick the body shape, draw it in place, act on what the
//! frame decided.
//!
//! The tab's editor and editing history stay in the document tool for the whole session. A text
//! frame borrows that state directly while it paints and releases it at the end of the same call;
//! nothing is moved out of the tab or swapped for a placeholder.

use std::path::PathBuf;

use crate::*;

use crate::app::view::binary_body::{self, BinaryChoice};
use crate::app::view::viewer::TextPaint;
use crate::configure::plain;
use crate::configure::plain::viewer::ViewInputs;
use crate::configure::plain::{FrameStart, Settled};

impl App {
    /// Let the active configuration draw the body when it needs the host to do it.
    pub(crate) fn body_from_the_configuration(&mut self, ui: &mut egui::Ui) -> bool {
        let index = self.active;
        self.ensure_instance_for(index);
        let editable = matches!(self.mode, crate::Mode::Edit) && self.editable();
        let bytes = self.tabs.get(index).map_or(0, |doc| doc.size());
        let (wants_text, wants_form) = self
            .state
            .get(index)
            .and_then(|state| state.instance.as_ref())
            .map(|instance| {
                (
                    instance.render.wants_text_body(editable, bytes),
                    instance.render.wants_conf_form(),
                )
            })
            .unwrap_or((false, false));
        if wants_text {
            self.draw_text_body(ui, index, editable);
            return true;
        }
        if wants_form {
            self.show_conf_form(ui);
            return true;
        }
        false
    }

    /// Draw the active text configuration's body directly over the document tool's state.
    fn draw_text_body(&mut self, ui: &mut egui::Ui, index: usize, editable: bool) {
        let undo = self.lsp_claims_history(true);
        let redo = self.lsp_claims_history(false);
        let path = self.active_path();
        if let Some(session) = self.session_mut() {
            session.claims_undo = undo;
            session.claims_redo = redo;
            // `Ctrl-c` needs the file's comment token; publish it before the viewer takes the keys.
            plain::keys::helix_comment::publish(session, path.as_deref());
            // `>` and `<` indent by the file's own unit (Rust four spaces, data two, unknown one),
            // which only this frame knows because only it knows the path.
            plain::keys::helix_indent::publish(session, path.as_deref());
        }
        // A binary file under a text configuration has no text to draw: the notice takes the
        // place of the body. Checked before anything is measured, because there is nothing to
        // measure, and the image configuration (or any other renderer) never reaches here.
        if self.state.get(index).is_some_and(|state| state.file.binary == Some(true))
            && !configure(self.resolved_config()).renders_binary()
        {
            let Some((path, size)) = self.tabs.get(index).map(|doc| {
                let path = match doc.source() {
                    Source::Direct(path) => Some(path.clone()),
                    _ => None,
                };
                (path, doc.size())
            }) else {
                return;
            };
            let choice = binary_body::binary_body(ui, path.as_deref(), size);
            self.apply_binary_choice(choice);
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
        // The configuration's typography, read before anything is borrowed mutably.
        let font = self.body_font();
        // Asked before the document is borrowed: whether this tab refuses input and paints a mapping.
        let read_only = self.is_read_only();
        let wrap_on = self.body_wrap();
        // The key table this tab types with: the configuration may own it, and when it says
        // nothing the reader's setting decides. Read before the document is borrowed.
        let key_mode = self.active_key_mode();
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
        // Language-server marks for the active file, copied before the tab state is borrowed:
        // the view reads them as paint input and never keeps them past this frame.
        let lsp_path = self.active_path();
        let (diagnostics, inlays, semantic) = self.lsp_paint_marks(lsp_path.as_deref());
        let palette = crate::theme::active();
        let path: Option<PathBuf> = self
            .tabs
            .get(index)
            .map(|doc| match doc.source() {
                Source::Direct(path) => Some(path.clone()),
                _ => None,
            })
            .unwrap_or(None);
        let lsp_completion = self.lsp.owns_completion(path.as_deref());
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        state.view.syntax.set_semantic(semantic, *palette);
        let paint = TextPaint {
            font_size,
            font,
            read_only,
            highlight,
            matches,
            current_match,
            block_enter,
            indent_unit,
            wrap_on,
            symbols,
            keywords,
            diagnostics,
            inlays,
            lsp_completion,
        };
        let paint: ViewInputs<'_> = paint.inputs(editable);
        let App { state, next_gen, .. } = self;
        let Some((doc, state)) = state.get_doc_and_state_mut(index) else {
            return;
        };
        let Data::Text(text) = doc.data_mut() else {
            return;
        };
        let start = FrameStart {
            text,
            path: path.as_deref(),
            read_only,
            wrap_on,
            key_mode,
            editable,
            overlay,
            lsp_completion: paint.lsp_completion,
        };
        let settled = plain::show(ui, state, index, start, paint, next_gen);
        self.finish_settled(settled, ui.ctx());
        self.finish_text_body(ui);
    }

    /// Carry out what a painted text frame decided, now that the tools are released.
    fn finish_settled(&mut self, settled: Settled, ctx: &egui::Context) {
        self.lsp.anchor = settled.caret_anchor;
        self.lsp.pointer_hover = settled.pointer_hover;
        // The right-click menu answers with an action, exactly like the menu bar: applying it
        // here means the model has been let go of, so it can rebuild the document it touches.
        if let Some(action) = settled.menu {
            self.apply(action, ctx);
        }
        // Wrap cannot show a row longer than the index covers, so the tab goes back to
        // horizontal scrolling and the reader is told which row made that necessary.
        if let Some(row) = settled.long_row {
            // The window's switch is the reader's; one row too long for the index only turns
            // this tab sideways, and asking for wrapping again clears it.
            if let Some(state) = self.state.get_mut(self.active) {
                state.view.nowrap = true;
            }
            self.notice_error(format!(
                "第 {} 行太长（超过 {} 个字符），这一页改用横向滚动",
                row + 1,
                plain::wrap_map::LINE_CAP
            ));
        }
    }

    /// Carry out the choice a binary notice offered.
    fn apply_binary_choice(&mut self, choice: BinaryChoice) {
        match choice {
            BinaryChoice::Hex => {
                if let Some(hex) = crate::configure::hex::index() {
                    self.chose_config(hex);
                }
            }
            BinaryChoice::Choose => self.show_config = true,
            BinaryChoice::Nothing => {}
        }
    }

    /// The cards and commands are the plain body's own furniture, drawn after its frame.
    fn finish_text_body(&mut self, ui: &mut egui::Ui) {
        let path = self.active_path();
        let facts = plain::overlays::Facts::of(self);
        // The cards draw against the tab's own session; whatever they ask the window to do is
        // carried out afterwards, once the session borrow has ended.
        let requests = self.session_mut().map(|session| {
            plain::keys::helix_register::set_path(session, path);
            plain::overlays::draw(ui, session, &facts)
        });
        for request in requests.unwrap_or_default() {
            plain::overlays::carry_out(self, request, ui.ctx());
        }
        crate::app::helix_command_run::run(self, ui.ctx());
    }

    /// A test's one-frame text body: draw directly over the tool's state and finish the furniture.
    #[cfg(test)]
    pub(crate) fn viewer_body(&mut self, ui: &mut egui::Ui, editable: bool) {
        let index = self.active;
        self.ensure_instance_for(index);
        self.draw_text_body(ui, index, editable);
    }
}
