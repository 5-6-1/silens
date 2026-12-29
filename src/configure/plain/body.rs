//! The App side of the viewer: tabs, models, and what to persist after a frame.
//!
//! `viewer.rs` knows how to draw and edit one document; this file knows which document,
//! where its text comes from, and how the result reaches the save path.

use super::viewer::{ViewSettings, view};
use crate::*;
impl crate::App {
    /// Draw the active tab through the unified viewer.
    pub(crate) fn viewer_body(&mut self, ui: &mut egui::Ui, editable: bool) {
        let index = self.active;
        let undo = self.lsp_claims_history(true);
        let redo = self.lsp_claims_history(false);
        super::session::with(ui.ctx(), |session| {
            session.claims_undo = undo;
            session.claims_redo = redo;
        });
        // `Ctrl-c` needs the file's comment token; publish it before the viewer takes the keys.
        super::keys::helix_comment::publish(ui.ctx(), self.active_path().as_deref());
        // `>` and `<` indent by the file's own unit (Rust four spaces, data two, unknown one),
        // which only this frame knows because only it knows the path.
        super::keys::helix_indent::publish(ui.ctx(), self.active_path().as_deref());
        // A binary file under a text configuration has no text to draw: the notice takes the
        // place of the body. Checked before anything is measured, because there is nothing to
        // measure — and the image configuration (or any other renderer) never reaches here.
        if self.state.get(index).is_some_and(|state| state.file.binary == Some(true))
            && !configure(self.resolved_config()).renders_binary()
        {
            let Some(doc) = self.tabs.get(index) else {
                return;
            };
            let path = match doc.source() {
                Source::Direct(path) => Some(path.clone()),
                _ => None,
            };
            let choice =
                crate::app::view::binary_body::binary_body(ui, path.as_deref(), doc.size());
            // The page offered the two doors; the shell is the only place that can open them.
            match choice {
                crate::app::view::binary_body::BinaryChoice::Hex => {
                    if let Some(index) = crate::configure::hex::index() {
                        self.chose_config(index);
                    }
                }
                crate::app::view::binary_body::BinaryChoice::Choose => self.show_config = true,
                crate::app::view::binary_body::BinaryChoice::Nothing => {}
            }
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
        let indent = highlight.as_ref().map(|_| indent_unit.as_str());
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
        let Some(doc) = self.tabs.get_mut(index) else {
            return;
        };
        let path = match doc.source() {
            Source::Direct(path) => Some(path.clone()),
            _ => None,
        };
        let Data::Text(text) = doc.data_mut() else {
            return;
        };
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        state.view.syntax.set_semantic(semantic, *palette);
        let rows_before = super::frame::begin(
            ui,
            state,
            super::frame::FrameStart {
                text,
                path: path.as_deref(),
                read_only,
                wrap_on,
                key_mode,
                editable,
                overlay,
                completing: self.lsp.completing(),
            },
        );
        let doc_state = state.edit.editor.as_mut().expect("the model was just built");
        let settings = &mut ViewSettings {
            font_size,
            font,
            palette: theme::active(),
            offset: state.view.edit_offset,
            x_offset: state.view.x_offset,
            look: &mut state.view.scroll_look,
            editable,
            // Read-only refuses the change, not the cursor: the reader still has to see where
            // they are before deciding what to do about it.
            caret: editable || read_only,
            gutter: true,
            highlight,
            matches: &matches,
            current_match,
            rows: &mut state.view.rows,
            block_enter,
            indent,
            // No row cap any more: the index is measured a budget at a time, so even a 500 MB
            // file becomes wrap-ready after a few seconds of frames.
            wrap_enabled: wrap_on,
            wrap_cache: &mut state.view.wrap_cache,
            wrap_width: &mut state.view.wrap_width,
            wrap_pin: Some(&mut state.view.wrap_pin),
            // A worker fills the index for a mapping; the frame then never blocks on it.
            wrap_measured_elsewhere: state.view.wrap_tail.is_some(),
            folds: Some(&mut state.view.folds),
            syntax: Some(&mut state.view.syntax),
            followed: &mut state.view.followed_caret,
            woken: Some(&state.view.caret_woken),
            row_width: Some(&mut state.view.row_width),
            // Rainbow brackets are built as the view walks down the file, so the index starts
            // empty and knows how many rows it is for on its first frame.
            brackets: Some(state.view.brackets.get_or_insert_default()),
            // Only a tab the reader can type into offers a list; a mapping has no editor and a
            // read-only page has nothing to complete into.
            complete: (editable && !self.lsp.completing()).then_some(&mut state.view.complete),
            symbols: &symbols,
            keywords,
            diagnostics: &diagnostics,
            inlays: &inlays,
        };
        let outcome = view(ui, doc_state, index, settings);
        let settled = super::frame::settle(
            ui,
            state,
            path.as_deref(),
            text.crlf,
            rows_before,
            &mut self.next_gen,
            outcome,
        );
        let menu = settled.menu;
        let long_row = settled.long_row;
        self.lsp.anchor = settled.caret_anchor;
        self.lsp.pointer_hover = settled.pointer_hover;
        // The right-click menu answers with an action, exactly like the menu bar: applying it
        // here means the model has been let go of, so it can rebuild the document it touches.
        if let Some(action) = menu {
            self.apply(action, ui.ctx());
        }
        // Wrap cannot show a row longer than the index covers, so the tab goes back to
        // horizontal scrolling and the reader is told which row made that necessary — the
        // alternative was a page that quietly ended mid-row.
        if let Some(row) = long_row {
            // The window's switch is the reader's; one row too long for the index only turns this
            // tab sideways, and asking for wrapping again clears it.
            self.state[self.active].view.nowrap = true;
            self.notice_error(format!(
                "第 {} 行太长（超过 {} 个字符），这一页改用横向滚动",
                row + 1,
                super::wrap_map::LINE_CAP
            ));
        }
        // The cards are the plain body's own furniture, drawn by the configuration that owns them.
        super::keys::helix_register::set_path(ui.ctx(), self.active_path());
        super::overlays::draw(ui, self);
        super::keys::helix_command_run::run(self, ui.ctx());
    }
}
