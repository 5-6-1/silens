//! The Ctrl+P palette: candidates, fuzzy ranking, and the overlay.

use crate::{App, Source, theme};

impl App {
    pub(crate) fn known_files(&self) -> Vec<std::path::PathBuf> {
        let mut files: Vec<std::path::PathBuf> = Vec::new();
        if let Some(sidebar) = &self.sidebar {
            for entries in sidebar.listings.values() {
                files.extend(
                    entries.iter().filter(|entry| !entry.is_dir).map(|entry| entry.path.clone()),
                );
            }
        }
        files.extend(self.tabs.iter().filter_map(|doc| match doc.source() {
            Source::Direct(path) => Some(path.clone()),
            _ => None,
        }));
        // Without a sidebar there are no cached listings, so the folder of the
        // active file is read once: a command palette that finds nothing is worse
        // than no palette at all.
        if files.len() < 4
            && let Some(path) = self.tabs.get(self.active).and_then(|doc| match doc.source() {
                Source::Direct(path) => path.parent().map(std::path::Path::to_path_buf),
                _ => None,
            })
            && let Ok(entries) = std::fs::read_dir(path)
        {
            files.extend(
                entries
                    .filter_map(Result::ok)
                    .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
                    .take(4000)
                    .map(|entry| entry.path()),
            );
        }
        files.sort();
        files.dedup();
        files
    }

    /// Read the first characters of a palette that has only just appeared.
    ///
    /// The field takes the keyboard a frame late, and a reader types in the same breath as they
    /// press the chord: those characters used to be typed into the document behind the palette.
    /// They are read into the query here, out of the events the body would have seen.
    pub(crate) fn quick_take_typing(&mut self, ctx: &egui::Context) {
        if !self.quick.as_ref().is_some_and(|quick| quick.focus) {
            return;
        }
        let typed: String = ctx.input(|input| {
            input
                .events
                .iter()
                .filter_map(|event| match event {
                    egui::Event::Text(text) => Some(text.clone()),
                    _ => None,
                })
                .collect()
        });
        if typed.is_empty() {
            return;
        }
        if let Some(quick) = self.quick.as_mut() {
            quick.query.push_str(&typed);
        }
        ctx.input_mut(|input| input.events.retain(|event| !matches!(event, egui::Event::Text(_))));
    }

    pub(crate) fn quick_open_overlay(&mut self, ctx: &egui::Context) {
        let Some(mut quick) = self.quick.take() else {
            return;
        };
        // The list is read again every time the palette opens: a file created while the editor
        // was running used to be invisible until the process restarted, which made the palette
        // disagree with the folder the reader was looking at.
        if quick.all.is_empty() || quick.focus {
            quick.all = self.known_files();
        }
        let mut open_this: Option<std::path::PathBuf> = None;
        let mut close = false;

        // Ranked once per frame; a few hundred files makes this free.
        let mut hits: Vec<(u32, std::path::PathBuf)> = quick
            .all
            .iter()
            .filter_map(|path| quick_rank(&quick.query, path).map(|score| (score, path.clone())))
            .collect();
        hits.sort_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1)));
        quick.selected = quick.selected.min(hits.len().saturating_sub(1));

        let window = egui::Window::new("快速打开")
            .id(egui::Id::unique("quick-open"))
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .fixed_size([460.0, 380.0])
            .fixed_pos(egui::pos2((ctx.content_rect().center().x - 230.0).max(0.0), 96.0))
            .interactable(true)
            .show(ctx, |ui| {
                ui.set_min_width(460.0);
                let field = ui.add(
                    egui::TextEdit::singleline(&mut quick.query)
                        .hint_text("输入文件名…")
                        .desired_width(f32::INFINITY)
                        .frame(theme::field()),
                );
                // Keep asking until the field actually holds the focus. Asking once was not
                // enough: the palette appears and the reader types in the same breath, and the
                // first frame is not always the frame the field takes the keyboard.
                if quick.focus {
                    if field.has_focus() {
                        quick.focus = false;
                    } else {
                        field.request_focus();
                    }
                }
                let moves = ui.input(|input| {
                    (
                        input.key_pressed(egui::Key::ArrowDown),
                        input.key_pressed(egui::Key::ArrowUp),
                        input.key_pressed(egui::Key::Enter),
                        input.key_pressed(egui::Key::Escape),
                    )
                });
                if moves.0 && !hits.is_empty() {
                    quick.selected = (quick.selected + 1).min(hits.len() - 1);
                }
                if moves.1 {
                    quick.selected = quick.selected.saturating_sub(1);
                }
                if moves.2
                    && let Some((_, path)) = hits.get(quick.selected)
                {
                    open_this = Some(path.clone());
                }
                if moves.3 {
                    close = true;
                }
                ui.add_space(4.0);
                egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    for (index, (_, path)) in hits.iter().take(80).enumerate() {
                        let name = path.file_name().map_or_else(
                            || path.display().to_string(),
                            |name| name.to_string_lossy().into_owned(),
                        );
                        let parent = path
                            .parent()
                            .map_or_else(String::new, |parent| parent.display().to_string());
                        let selected = index == quick.selected;
                        let response = ui
                            .horizontal(|ui| {
                                let marked = if selected { "›" } else { " " };
                                let name_text = if selected {
                                    egui::RichText::new(format!("{marked} {name}"))
                                        .color(theme::accent())
                                } else {
                                    egui::RichText::new(format!("{marked} {name}"))
                                };
                                let clicked = ui.selectable_label(selected, name_text).clicked();
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(parent)
                                                .size(10.5)
                                                .color(theme::text3()),
                                        );
                                    },
                                );
                                clicked
                            })
                            .inner;
                        if response {
                            open_this = Some(path.clone());
                        }
                    }
                    if hits.is_empty() {
                        ui.label(
                            egui::RichText::new("没有匹配的文件").size(11.5).color(theme::text3()),
                        );
                    }
                });
            });

        // A click anywhere else is the reader leaving the palette: close it, but leave the click
        // alone — whatever is behind has to receive it. The window's own rect is the test, because
        // `any_click` alone would also fire for a row pick or a caret placed in the query.
        if let Some(window) = window {
            let outside = ctx.input(|input| {
                input.pointer.any_click()
                    && input
                        .pointer
                        .interact_pos()
                        .is_some_and(|pos| !window.response.rect.contains(pos))
            });
            close |= outside;
        }
        if let Some(path) = open_this {
            self.open(path);
            close = true;
        }
        if !close {
            self.quick = Some(quick);
        }
    }
}

/// Cheap subsequence score for the quick-open palette: 0 is a perfect match,
/// higher is worse. `None` means the query does not fit the path at all.
fn quick_rank(query: &str, path: &std::path::Path) -> Option<u32> {
    if query.is_empty() {
        return Some(0);
    }
    let name = path
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().to_ascii_lowercase());
    let needle = query.to_ascii_lowercase();
    // A name hit always beats a directory-only hit.
    let mut position = 0usize;
    let mut score = 0u32;
    let mut previous_hit = None;
    for character in name.chars() {
        if let Some(next) = needle[position..].chars().next()
            && next == character
        {
            score += match previous_hit {
                Some(last) if last + 1 == position => 0,
                _ => 4,
            };
            previous_hit = Some(position);
            position += character.len_utf8();
            if position >= needle.len() {
                return Some(score + name.len() as u32);
            }
        }
    }
    let haystack = path.to_string_lossy().to_ascii_lowercase();
    haystack.contains(&needle).then_some(score + 1000 + haystack.len() as u32)
}

/// A keyboard-first file picker: the query, the matches, and the highlighted one.
#[derive(Default)]
pub(crate) struct QuickOpen {
    pub(crate) query: String,
    pub(crate) all: Vec<std::path::PathBuf>,
    pub(crate) selected: usize,
    /// The field takes focus on the frame it appears.
    pub(crate) focus: bool,
}

#[cfg(test)]
mod quick_tests {
    use super::*;

    #[test]
    fn rank_finds_a_subsequence() {
        let path = std::path::PathBuf::from(r"D:\spike\kitchen-sink.md");
        assert!(quick_rank("kitchen", &path).is_some(), "kitchen should match");
        assert!(quick_rank("ks", &path).is_some(), "initials should match");
        assert!(quick_rank("zzz", &path).is_none(), "zzz should not match");
    }

    /// The list is read again each time the palette opens: a file written while the editor was
    /// running has to be findable without a restart.
    #[test]
    fn the_candidates_are_read_again_on_every_open() {
        let dir = std::env::temp_dir().join("jo-quick-refresh");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a folder");
        let first = dir.join("first.txt");
        std::fs::write(&first, b"a").expect("the first file");
        let mut app = crate::App::new();
        app.tabs.push(crate::Document::open(&first).expect("a document"));
        app.state.push(crate::TabState::default());
        app.active = 0;
        // The palette remembers a list from before; the folder has a new file in it.
        app.quick =
            Some(QuickOpen { all: vec![first.clone()], focus: true, ..QuickOpen::default() });
        let later = dir.join("later.txt");
        std::fs::write(&later, b"b").expect("the later file");
        let ctx = egui::Context::default();
        let _ = crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
            app.quick_open_overlay(ui.ctx())
        });
        let all = app.quick.as_ref().expect("the palette is still up").all.clone();
        assert!(all.contains(&later), "the new file is a candidate: {all:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Typing in the same breath as pressing the chord must reach the query, not the document.
    #[test]
    fn the_first_keystrokes_land_in_the_query() {
        let mut app = crate::App::new();
        app.tabs.push(crate::Document::untitled());
        app.state.push(crate::TabState {
            edit: crate::TabEdit {
                editor: Some(crate::app::doc::Doc::new("text".to_owned())),
                ..crate::TabEdit::default()
            },
            ..crate::TabState::default()
        });
        app.active = 0;
        app.quick = Some(QuickOpen { focus: true, ..QuickOpen::default() });
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            events: vec![egui::Event::Text("ab".to_owned())],
            ..Default::default()
        };
        let _ = crate::test_frame::run(&ctx, input, |ui| app.handle_keys(ui.ctx()));
        assert_eq!(app.quick.as_ref().expect("still open").query, "ab", "the query takes them");
        assert_eq!(
            app.state[0].edit.editor.as_ref().expect("an editor").text().as_ref(),
            "text",
            "and the document does not"
        );
    }

    #[test]
    fn ranks_a_real_folder() {
        let dir = std::env::temp_dir().join("just-open-quick-test");
        let _ = std::fs::create_dir_all(&dir);
        let plain = dir.join("alpha.txt");
        let task = dir.join("one-task.md");
        let _ = std::fs::write(&plain, b"a");
        let _ = std::fs::write(&task, b"t");
        let files = [plain, task];
        let hits: Vec<_> = files.iter().filter(|path| quick_rank("task", path).is_some()).collect();
        assert_eq!(hits.len(), 1, "only the task file should match");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
