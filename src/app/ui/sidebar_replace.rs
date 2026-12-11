//! The replace row under the folder search, and the card that says what it would do.
//!
//! The search finds places; this rewrites them. It is a second field rather than a second dialog
//! because the reader is already looking at the matches, and one card because two hundred files
//! changing without a word is not something a text editor gets to do quietly.

use crate::*;

/// A replacement worked out and waiting for a yes.
pub(crate) struct Pending {
    pub(crate) plan: super::super::control::folder_replace::Plan,
    /// The text that will be written, so the card can say what changed into what.
    pub(crate) with: String,
    pub(crate) query: String,
}

impl App {
    /// The replace field and its one button, in `rect`.
    pub(crate) fn sidebar_replace_ui(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        let mut pressed = false;
        let mut row = egui::Ui::new(
            ui.ctx().clone(),
            egui::Id::unique("sidebar-replace"),
            egui::UiBuilder::new().max_rect(rect),
        );
        row.set_clip_rect(rect);
        row.horizontal(|ui| {
            let button_width = 58.0;
            let field_width = (rect.width() - button_width - 6.0).max(60.0);
            let Some(sidebar) = self.sidebar.as_mut() else {
                return;
            };
            ui.add(
                egui::TextEdit::singleline(&mut sidebar.replace)
                    .align(egui::Align2::LEFT_TOP)
                    .frame(theme::field())
                    .id(egui::Id::unique("sidebar-replace-text"))
                    .desired_width(field_width)
                    .hint_text("替换为"),
            );
            pressed = ui
                .add_sized(
                    egui::vec2(button_width, 22.0),
                    egui::Button::new(egui::RichText::new("全部替换").size(11.5)),
                )
                .on_hover_text("把搜索到的每一处都改成上面这段文字，一处都不猜")
                .clicked();
        });
        // Planning reads files, so it happens after the row has been drawn, not inside it.
        if pressed {
            self.plan_replace();
        }
    }

    /// Work out what a replace-all would do; nothing is written here.
    fn plan_replace(&mut self) {
        let Some(sidebar) = self.sidebar.as_ref() else {
            return;
        };
        let query = sidebar.query.trim().to_owned();
        let with = sidebar.replace.clone();
        // A file-name hit (line 0) is not a place in the text, so it is not a place to replace.
        let paths: Vec<PathBuf> =
            sidebar.results.iter().filter(|hit| hit.line > 0).map(|hit| hit.path.clone()).collect();
        let options = self.find_options();
        let matcher = match crate::app::find::matcher::Matcher::new(&query, options) {
            Ok(matcher) => matcher,
            Err(error) => {
                self.notice_error(format!("搜索式有误：{error}"));
                return;
            }
        };
        let mut busy: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();
        for (index, state) in self.state.iter().enumerate() {
            if !state.edit.dirty {
                continue;
            }
            if let Some(doc) = self.tabs.get(index)
                && let Source::Direct(path) = doc.source()
            {
                busy.insert(path.clone());
            }
        }
        let plan = crate::app::control::folder_replace::plan(&paths, &matcher, &with, &busy);
        if plan.is_empty() {
            let note = if plan.skipped.is_empty() {
                "没有可替换的地方".to_owned()
            } else {
                format!("{} 个文件被跳过，没有可替换的地方", plan.skipped.len())
            };
            self.notice_info(note);
            return;
        }
        if let Some(sidebar) = self.sidebar.as_mut() {
            sidebar.pending = Some(Pending { plan, with, query });
        }
    }

    /// The card: how many places, in how many files, and the two answers.
    pub(crate) fn replace_card(&mut self, ctx: &egui::Context) {
        let Some(sidebar) = self.sidebar.as_ref() else {
            return;
        };
        let Some(pending) = sidebar.pending.as_ref() else {
            return;
        };
        let (files, places, truncated) =
            (pending.plan.files(), pending.plan.places(), pending.plan.truncated);
        let sample: Vec<(String, usize)> =
            pending.plan.sample().into_iter().map(|(path, count)| (name_of(path), count)).collect();
        let skipped: Vec<String> = pending
            .plan
            .skipped
            .iter()
            .map(|(path, reason)| format!("{}（{reason}）", name_of(path)))
            .collect();
        let (with, query) = (pending.with.clone(), pending.query.clone());
        let mut answer: Option<bool> = None;
        let response = egui::Modal::new(egui::Id::unique("replace-modal")).show(ctx, |ui| {
            ui.set_min_width(340.0);
            ui.label(egui::RichText::new("替换全部").size(14.0));
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(format!(
                    "把 {files} 个文件里的 {places} 处「{query}」换成「{with}」"
                ))
                .size(12.0),
            );
            for (name, count) in &sample {
                ui.label(
                    egui::RichText::new(format!("· {name}：{count} 处"))
                        .size(11.5)
                        .color(theme::text2()),
                );
            }
            if files > sample.len() {
                ui.label(
                    egui::RichText::new(format!("……还有 {} 个文件", files - sample.len()))
                        .size(11.5)
                        .color(theme::text2()),
                );
            }
            if truncated {
                ui.label(
                    egui::RichText::new("搜索到的文件超过 200 个，这次只改前 200 个")
                        .size(11.5)
                        .color(theme::error()),
                );
            }
            for line in &skipped {
                ui.label(
                    egui::RichText::new(format!("跳过 {line}")).size(11.5).color(theme::text3()),
                );
            }
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("写入后不能整体撤销；打开着且有未保存改动的文件已跳过")
                    .size(11.0)
                    .color(theme::text3()),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("替换").clicked() {
                    answer = Some(true);
                }
                if ui.button("取消").clicked() {
                    answer = Some(false);
                }
            });
        });
        if response.should_close() && answer.is_none() {
            answer = Some(false);
        }
        match answer {
            Some(true) => {
                let Some(pending) =
                    self.sidebar.as_mut().and_then(|sidebar| sidebar.pending.take())
                else {
                    return;
                };
                let (written, failures) = pending.plan.commit();
                if failures.is_empty() {
                    self.notice_info(format!("替换了 {written} 个文件"));
                } else {
                    let first = &failures[0];
                    self.notice_error(format!(
                        "{} 个文件写不进去，第一个是 {}：{}",
                        failures.len(),
                        first.0.display(),
                        first.1
                    ));
                }
                // The kept search results now describe text that is no longer there.
                let options = self.find_options();
                if let Some(sidebar) = self.sidebar.as_mut() {
                    sidebar.set_options(options);
                    sidebar.restart_search();
                }
            }
            Some(false) => {
                if let Some(sidebar) = self.sidebar.as_mut() {
                    sidebar.pending = None;
                }
            }
            None => {}
        }
    }
}

/// The file's own name: a card listing full paths says nothing a row can show.
fn name_of(path: &std::path::Path) -> String {
    path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
}
