//! The shell's side of the configured body: lend the text view its document, put it back, act.
//!
//! The instance is taken out of its slot for the call, the renderer decides whether it needs the
//! text tool, and the shell gathers or restores everything around it. Nothing here branches on
//! which configuration is open.

use crate::*;

use crate::app::view::binary_body::BinaryChoice;
use crate::app::view::viewer::TextPaint;
use crate::configure::BodyEnv;
use crate::configure::plain;
use crate::configure::plain::text_view::{TextView, TextViewFlags};

impl App {
    /// Let the active configuration draw the body when it needs the host to do it.
    ///
    /// The tab's own instance is taken out of its slot for the call: `body` needs the whole shell
    /// as host, and the shell cannot lend that out while it still borrows the slot. It goes back
    /// afterwards unless the call switched configuration or already created a fresh instance.
    pub(crate) fn body_from_the_configuration(&mut self, ui: &mut egui::Ui) -> bool {
        let index = self.active;
        self.ensure_instance_for(index);
        let Some(mut instance) = self.state.get_mut(index).and_then(|state| state.instance.take())
        else {
            return false;
        };
        let editable = matches!(self.mode, crate::Mode::Edit) && self.editable();
        let wants = instance.render.wants_text_body(editable);
        let wants_form = instance.render.wants_conf_form();
        let mut frame = if wants { self.take_text_view(ui) } else { None };
        let mut form = if wants_form { self.take_conf_form(ui) } else { None };
        let handled = {
            let mut env = BodyEnv { host: self, text: frame.as_mut(), form: form.as_mut() };
            instance.render.body(ui, &mut env, editable)
        };
        if let Some(frame) = frame {
            let furniture = self.restore_text_view(frame, ui.ctx());
            if furniture {
                self.finish_text_body(ui);
            }
        }
        if let Some(form) = form {
            self.restore_conf_form(form, ui.ctx());
        }
        let still_current = self.resolved_config_for(index) == instance.config;
        if still_current
            && let Some(state) = self.state.get_mut(index)
            && state.instance.is_none()
        {
            state.instance = Some(instance);
        }
        handled
    }

    /// Gather one frame's copied inputs and lend the active text document and state to the tool.
    pub(crate) fn take_text_view(&mut self, ui: &mut egui::Ui) -> Option<TextView> {
        let index = self.active;
        let undo = self.lsp_claims_history(true);
        let redo = self.lsp_claims_history(false);
        plain::session::with(ui.ctx(), |session| {
            session.claims_undo = undo;
            session.claims_redo = redo;
        });
        // `Ctrl-c` needs the file's comment token; publish it before the viewer takes the keys.
        plain::keys::helix_comment::publish(ui.ctx(), self.active_path().as_deref());
        // `>` and `<` indent by the file's own unit (Rust four spaces, data two, unknown one),
        // which only this frame knows because only it knows the path.
        plain::keys::helix_indent::publish(ui.ctx(), self.active_path().as_deref());
        // A binary file under a text configuration has no text to draw: the notice takes the
        // place of the body. Checked before anything is measured, because there is nothing to
        // measure, and the image configuration (or any other renderer) never reaches here.
        if self.state.get(index).is_some_and(|state| state.file.binary == Some(true))
            && !configure(self.resolved_config()).renders_binary()
        {
            let doc = self.tabs.get(index)?;
            let path = match doc.source() {
                Source::Direct(path) => Some(path.clone()),
                _ => None,
            };
            return Some(TextView::binary(index, self.next_gen, path, doc.size()));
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
        let completing = self.lsp.completing();
        let state = self.state.get_mut(index)?;
        state.view.syntax.set_semantic(semantic, *palette);
        let doc = self.tabs.get(index)?;
        if !matches!(doc.data(), Data::Text(_)) {
            return None;
        }
        let path = match doc.source() {
            Source::Direct(path) => Some(path.clone()),
            _ => None,
        };
        let next_gen = self.next_gen;
        let doc = std::mem::replace(self.tabs.get_mut(index)?, Document::untitled());
        let state = std::mem::take(self.state.get_mut(index)?);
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
            completing,
        };
        let flags = TextViewFlags { read_only, wrap_on, key_mode, overlay };
        Some(TextView::text(index, next_gen, doc, state, path, flags, paint))
    }

    /// Put back the borrowed document and state, then carry out what the frame decided.
    /// Returns whether the plain body's furniture (overlays and commands) should run.
    pub(crate) fn restore_text_view(&mut self, frame: TextView, ctx: &egui::Context) -> bool {
        let parts = frame.into_parts();
        let index = parts.index;
        if let Some(doc) = parts.doc
            && let Some(slot) = self.tabs.get_mut(index)
        {
            *slot = doc;
        }
        if let Some(state) = parts.state
            && let Some(slot) = self.state.get_mut(index)
        {
            *slot = state;
        }
        self.next_gen = parts.next_gen;
        let mut furniture = false;
        if let Some(settled) = parts.settled {
            furniture = true;
            let menu = settled.menu;
            let long_row = settled.long_row;
            self.lsp.anchor = settled.caret_anchor;
            self.lsp.pointer_hover = settled.pointer_hover;
            // The right-click menu answers with an action, exactly like the menu bar: applying it
            // here means the model has been let go of, so it can rebuild the document it touches.
            if let Some(action) = menu {
                self.apply(action, ctx);
            }
            // Wrap cannot show a row longer than the index covers, so the tab goes back to
            // horizontal scrolling and the reader is told which row made that necessary.
            if let Some(row) = long_row {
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
        if let Some(choice) = parts.binary {
            // The page offered the two doors; the shell is the only place that can open them.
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
        furniture
    }

    /// The cards and commands are the plain body's own furniture, drawn after its frame.
    fn finish_text_body(&mut self, ui: &mut egui::Ui) {
        plain::keys::helix_register::set_path(ui.ctx(), self.active_path());
        plain::overlays::draw(ui, self);
        plain::keys::helix_command_run::run(self, ui.ctx());
    }

    /// A test's one-frame text body: gather, draw, restore, and finish the plain furniture.
    #[cfg(test)]
    pub(crate) fn viewer_body(&mut self, ui: &mut egui::Ui, editable: bool) {
        let Some(mut frame) = self.take_text_view(ui) else {
            return;
        };
        frame.show(ui, editable);
        let furniture = self.restore_text_view(frame, ui.ctx());
        if furniture {
            self.finish_text_body(ui);
        }
    }
}
