//! Modal frames and the small bodies that are not a text view.

use crate::i18n::Val;
use crate::*;

use crate::i18n;

impl App {
    /// Modal frames: unsaved changes, help, about, and the palette.
    pub(crate) fn overlays(&mut self, ctx: &egui::Context) {
        self.quick_open_overlay(ctx);
        self.unsaved_card(ctx);
        // The replace-all confirmation sits with the others: it is a question about every file
        // the search found, not a panel.
        self.replace_card(ctx);
        if self.goto_open {
            // A card, not a floating window: it used to stay on screen when the reader clicked
            // the page behind it, and it said nothing about a line number that could not be read.
            let mut jump = None;
            let mut typed = String::new();
            let response = egui::Modal::new(egui::Id::unique("goto-modal")).show(ctx, |ui| {
                ui.set_min_width(260.0);
                ui.label(egui::RichText::new(i18n::t("goto-title")).size(14.0));
                ui.horizontal(|ui| {
                    ui.label(i18n::t("goto-line"));
                    let field = ui.add(
                        egui::TextEdit::singleline(&mut self.goto_line)
                            .align(egui::Align2::LEFT_TOP)
                            .id(egui::Id::unique("goto-input"))
                            .desired_width(90.0),
                    );
                    if self.goto_focus {
                        field.request_focus();
                        self.goto_focus = false;
                    }
                    typed = self.goto_line.trim().to_owned();
                    let entered = crate::configure::input_facts::InputFacts::capture(ui.ctx())
                        .pressed(egui::Key::Enter);
                    if ui.button(i18n::t("goto-go")).clicked() || entered {
                        jump = match typed.parse::<usize>() {
                            Ok(line) if line > 0 => Some(line),
                            _ => None,
                        };
                    }
                });
                // Say what is wrong where the reader is looking, rather than doing nothing.
                if !typed.is_empty() && typed.parse::<usize>().map(|n| n == 0).unwrap_or(true) {
                    ui.label(
                        egui::RichText::new(i18n::t("goto-bad")).size(11.5).color(theme::error()),
                    );
                }
            });
            if response.should_close() {
                self.goto_open = false;
            }
            if let Some(line) = jump {
                // A renderer without line identity (foreign HTML, PDF) says so
                // instead of scrolling to a guessed place.
                let view_mode = self.mode == Mode::View;
                let handled = match self.instance_mut() {
                    Some(render) if view_mode => render.goto_line(line),
                    _ => false,
                };
                let at = |key: &str| i18n::tf(key, &[("line", Val::Num(line as f64))]);
                self.notice_info(if handled {
                    at("goto-jumped-renderer")
                } else if self.mode == Mode::View {
                    at("goto-jumped-unsupported")
                } else {
                    at("goto-jumped")
                });
                if !handled && self.mode != Mode::View {
                    self.jump_to_line(line);
                }
                self.goto_open = false;
            }
        }
        if self.show_shortcuts {
            // A modal closes on Escape and on a click outside, which is what a
            // help sheet should do.
            let response = egui::Modal::new(egui::Id::unique("shortcuts-modal")).show(ctx, |ui| {
                ui.set_min_width(360.0);
                ui.label(egui::RichText::new(i18n::t("shortcuts")).size(15.0));
                ui.add_space(6.0);
                // The sheet is a table in `shortcuts.rs`, not a list written here: the keys the
                // code answers and the keys the reader is shown are then the same set.
                // Whichever table is in force on this tab: a page prints the ordinary keys, because
                // those are the keys it answers.
                let helix = self.active_key_mode() == crate::settings::KeyMode::Helix;
                for section in super::shortcuts::sections(helix) {
                    ui.label(
                        egui::RichText::new(i18n::t(section.title))
                            .size(12.0)
                            .color(theme::text2()),
                    );
                    ui.add_space(2.0);
                    for line in section.lines {
                        ui.horizontal(|ui| {
                            ui.add_sized(
                                [150.0, 18.0],
                                egui::Label::new(
                                    egui::RichText::new(line.keys).monospace().size(12.0),
                                ),
                            );
                            ui.label(egui::RichText::new(i18n::t(line.what)).size(12.5));
                        });
                    }
                    ui.add_space(8.0);
                }
            });
            if response.should_close() {
                self.show_shortcuts = false;
            }
        }
    }
    /// Reload every open file whose mtime moved on disk. Dirty tabs are never
    /// clobbered; they get a hint instead. Called at most twice a second.
    /// A file changed on disk while this tab had unsaved edits: ask instead of
    /// guessing. Floats at the top of the body so no layout shifts are needed.
    pub(crate) fn conflict_banner(&mut self, ui: &mut egui::Ui, body: egui::Rect) {
        if self.conflicts.is_empty() {
            return;
        }
        let index = if self.conflicts.contains(&self.active) {
            self.active
        } else {
            match self.conflicts.iter().next() {
                Some(index) => *index,
                None => return,
            }
        };
        let name = self.tabs.get(index).map(|doc| doc.name().to_owned()).unwrap_or_default();

        let bar = egui::Rect::from_min_size(
            egui::pos2(body.left(), body.top()),
            egui::vec2(body.width(), 34.0),
        );
        ui.painter().rect_filled(bar, 0.0, theme::accent_soft());
        let mut bar_ui = egui::Ui::new(
            ui.ctx().clone(),
            egui::Id::unique(("conflict-banner", index)),
            egui::UiBuilder::new()
                .max_rect(bar.shrink2(egui::vec2(10.0, 4.0)))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        bar_ui.set_clip_rect(bar);
        bar_ui.label(
            egui::RichText::new(i18n::tf("conflict-title", &[("name", Val::Str(name.to_owned()))]))
                .size(12.0)
                .color(theme::text2()),
        );
        bar_ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(i18n::t("conflict-keep")).clicked() {
                if let Some(doc) = self.tabs.get(index) {
                    let stamp = match doc.source() {
                        Source::Direct(path) => std::fs::metadata(path).ok(),
                        _ => None,
                    };
                    if let Some(state) = self.state.get_mut(index) {
                        state.file.mtime = stamp.as_ref().and_then(|meta| meta.modified().ok());
                        state.file.disk_len = stamp.as_ref().map_or(0, std::fs::Metadata::len);
                    }
                }
                self.conflicts.remove(&index);
            }
            if ui.button(i18n::t("conflict-reload")).clicked() {
                if let Some(doc) = self.tabs.get(index)
                    && let Source::Direct(path) = doc.source()
                {
                    let path = path.clone();
                    let mtime = std::fs::metadata(&path)
                        .and_then(|meta| meta.modified())
                        .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
                    self.reload_tab(index, &path, mtime);
                }
                self.conflicts.remove(&index);
                self.notice_info(i18n::t("conflict-reloaded"));
            }
        });
    }

    pub(crate) fn empty_body(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let mut action = None;
        ui.vertical_centered(|ui| {
            ui.add_space(80.0);
            ui.label(
                egui::RichText::new(if self.sidebar.is_some() {
                    i18n::t("empty-pick-left")
                } else {
                    i18n::t("empty-title")
                })
                .size(17.0)
                .color(theme::text2()),
            );
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(i18n::t("empty-subtitle")).size(12.0).color(theme::text3()),
            );
            ui.add_space(20.0);
            let sized = egui::vec2(150.0, 34.0);
            if ui
                .add(
                    egui::Button::new(egui::RichText::new(i18n::t("empty-open-file")).size(13.5))
                        .min_size(sized),
                )
                .clicked()
            {
                action = Some(Action::OpenFile);
            }
            ui.add_space(8.0);
            if ui
                .add(
                    egui::Button::new(egui::RichText::new(i18n::t("empty-open-folder")).size(13.5))
                        .min_size(sized),
                )
                .clicked()
            {
                action = Some(Action::OpenFolder);
            }
        });
        if let Some(action) = action {
            self.apply(action, ctx);
        }
    }

    pub(crate) fn folder_body(&mut self, ui: &mut egui::Ui) {
        let Some(doc) = self.tabs.get(self.active) else {
            return;
        };
        let Data::Container(container) = doc.data() else {
            return;
        };
        let cursor = self.state.get(self.active).map_or(0, |state| state.view.cursor);
        let mut clicked = None;
        let mut opened = None;

        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for (index, member) in container.members.iter().enumerate() {
                let label = if member.is_dir {
                    format!("{}/", member.name)
                } else {
                    format!("{}  ·  {} B", member.name, member.size)
                };
                let row = ui.selectable_label(index == cursor, label);
                // A double click means the same as Space: walk into the member. A single click
                // only moves the cursor, because a listing is read far more often than opened.
                if row.double_clicked() {
                    opened = Some(index);
                } else if row.clicked() {
                    clicked = Some(index);
                }
            }
        });

        if let Some(index) = opened.or(clicked)
            && let Some(state) = self.state.get_mut(self.active)
        {
            state.view.cursor = index;
        }
        if opened.is_some() {
            self.open_selected();
        }
    }

    /// Execute a command a renderer raised (WebView shortcuts arrive this way).
    pub(crate) fn run_command(&mut self, command: configure::Command) {
        let structural = command.structural();
        // What an edit covered and what it wrote: the page draws those bytes as characters and
        // renders the rest of itself, so what the reader just wrote appears without unrendering it.
        let typed = match &command {
            configure::Command::Edit { span, text, .. } => Some((span.clone(), text.len())),
            _ => None,
        };
        match command {
            configure::Command::Save => {
                let index = self.active;
                self.save_tab(index);
            }
            // Nothing to write: the command exists so that the page is laid out again, which the
            // tail of this function does for every structural command.
            configure::Command::Refresh => {}
            configure::Command::Find => {
                self.find.open = true;
            }
            configure::Command::Goto => {
                self.goto_open = true;
                self.goto_line.clear();
                self.goto_focus = true;
            }
            configure::Command::CloseTab => {
                let index = self.active;
                self.request_close(index);
            }
            configure::Command::TableRow { add } => {
                self.table_command(crate::configure::markdown::format::Format::TableRow { add });
            }
            configure::Command::TableColumn { add } => {
                self.table_command(crate::configure::markdown::format::Format::TableColumn { add });
            }
            configure::Command::TableAlign(to) => {
                self.table_command(crate::configure::markdown::format::Format::TableAlign(to));
            }
            configure::Command::Parameter { key, value } => {
                self.set_parameter(key, value);
                self.persist();
            }
            configure::Command::Zoom(zoom) => self.zoom(configure::Action::Zoom(zoom)),
            // A document command from the configuration's own strip: it formats one of its runs, and
            // the shell only knows that it has to hand it back to the configuration.
            configure::Command::Format(format) => self.format_selection(format),
            configure::Command::Edit { span, text, run } => self.edit_span(span, &text, run),
            // The page names bytes and the editor moves its own caret: one cursor for both.
            configure::Command::Caret { at, extend } => self.move_caret(at, extend),
            configure::Command::Select { span } => self.select_span(span),
            // A click on a task box: one character, one undo step, no editor.
            configure::Command::Task { at } => self.toggle_task(at),
        }
        if structural && let Some(render) = self.instance_mut() {
            render.refreshed();
        } else if let Some((span, len)) = typed
            && let Some(render) = self.instance_mut()
        {
            // The words have to appear as they are typed; only the marks around them wait.
            render.typed(span, len);
        }
    }
}
