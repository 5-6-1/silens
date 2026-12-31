//! The Ctrl+P palette: candidates, fuzzy ranking, and the overlay.

use super::quick_rank;
use crate::configure::input_facts::InputFacts;
use crate::i18n;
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
    pub(crate) fn quick_take_typing(&mut self, input: &InputFacts<'_>) {
        if !self.quick.as_ref().is_some_and(|quick| quick.focus) {
            return;
        }
        let typed: String = {
            let events = input.events();
            events
                .iter()
                .filter_map(|event| match event {
                    egui::Event::Text(text) => Some(text.clone()),
                    _ => None,
                })
                .collect()
        };
        if typed.is_empty() {
            return;
        }
        if let Some(quick) = self.quick.as_mut() {
            quick.query.push_str(&typed);
        }
        input.retain(|event| !matches!(event, egui::Event::Text(_)));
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
            .filter_map(|path| {
                quick_rank::rank(&quick.query, path).map(|score| (score, path.clone()))
            })
            .collect();
        // A typed path is a file the reader already knows about: offering it beats ranking it.
        // The palette used to answer 「没有匹配的文件」 for a full path it could not find in the
        // cached folders, so pasting one in and pressing Enter did nothing.
        if !quick.query.trim().is_empty() {
            let typed = std::path::PathBuf::from(quick.query.trim());
            if typed.is_file() && !hits.iter().any(|(_, path)| path == &typed) {
                hits.insert(0, (0, typed));
            }
        }
        hits.sort_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1)));
        quick.selected = quick.selected.min(hits.len().saturating_sub(1));

        // The card is a reading surface, not a poster: wide enough to show a path beside its
        // name, and high enough off the top edge that it sits where the eye already is instead
        // of hanging from the title bar.
        let room = ctx.content_rect();
        let card_width = 560.0_f32.min((room.width() - 80.0).max(320.0));
        // Clear the menu bar: the card is a layer over the page, not part of its title.
        let card_top = room.top() + ((room.height() - 380.0) * 0.22).max(78.0);
        let window = egui::Window::new(i18n::t("quick-title"))
            .id(egui::Id::unique("quick-open"))
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .fixed_size([card_width, 380.0])
            .fixed_pos(egui::pos2((room.center().x - card_width / 2.0).max(room.left()), card_top))
            .interactable(true)
            .show(ctx, |ui| {
                ui.set_min_width(card_width);
                let field = ui.add(
                    egui::TextEdit::singleline(&mut quick.query)
                        .align(egui::Align2::LEFT_TOP)
                        .hint_text(i18n::t("quick-hint"))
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
                                // The folder follows its file instead of being pushed to the far
                                // edge: a reader's eye travels a few points, not the whole card.
                                // Two components are enough to tell two `notes.md` apart.
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(format!("  {}", tail_of(&parent)))
                                            .size(10.5)
                                            .color(theme::text3()),
                                    )
                                    .truncate(),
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
                            egui::RichText::new(i18n::t("quick-none"))
                                .size(11.5)
                                .color(theme::text3()),
                        );
                    }
                });
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(i18n::t("quick-keys")).size(10.5).color(theme::text3()),
                );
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

/// A keyboard-first file picker: the query, the matches, and the highlighted one.
#[derive(Default)]
pub(crate) struct QuickOpen {
    pub(crate) query: String,
    pub(crate) all: Vec<std::path::PathBuf>,
    pub(crate) selected: usize,
    /// The field takes focus on the frame it appears.
    pub(crate) focus: bool,
}

/// The last two components of a folder: enough to tell two files of the same name apart, short
/// enough to sit beside the name instead of a card's width away from it.
fn tail_of(parent: &str) -> String {
    let parts: Vec<&str> =
        parent.rsplit(['\\', '/']).filter(|part| !part.is_empty()).take(2).collect();
    if parts.is_empty() {
        return String::new();
    }
    parts.into_iter().rev().collect::<Vec<_>>().join("\\")
}

#[cfg(test)]
mod quick_tests;
