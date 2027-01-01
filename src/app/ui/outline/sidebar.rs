//! The folder sidebar: listings, search, and the tree rows.

use crate::i18n::{self, Val};
use crate::*;

/// One row of the folder tree.
pub(crate) struct TreeNode {
    pub(crate) name: String,
    pub(crate) path: PathBuf,
    pub(crate) is_dir: bool,
}
/// Left panel state: the root, its listings, and the current folder search.
#[derive(Default)]
pub(crate) struct Sidebar {
    root: PathBuf,
    pub(crate) query: String,
    /// What the second field says: the text a replace-all writes over every match.
    pub(crate) replace: String,
    /// A replace-all worked out and waiting for a yes.
    pub(crate) pending: Option<super::sidebar_replace::Pending>,
    pub(crate) results: Vec<super::folder_search::SearchHit>,
    /// The search in progress, if any.
    walk: Option<super::folder_search::Walk>,
    /// When the field last changed, so a pause starts the search.
    typed: Option<std::time::Instant>,
    /// Files the last finished walk read, for the status line.
    last_files: usize,
    /// The switches the last search was asked with.
    options: super::matcher::Options,
    pub(crate) expanded: std::collections::HashSet<PathBuf>,
    pub(crate) listings: std::collections::HashMap<PathBuf, Vec<TreeNode>>,
}

impl Sidebar {
    /// Start (or restart) the folder search for the current query.
    pub(crate) fn restart_search(&mut self) {
        self.results.clear();
        // The find bar's switches are the app's definition of a match, so a folder search uses
        // them too instead of lowercasing and calling `contains`.
        let options = self.options;
        self.walk = (!self.query.trim().is_empty())
            .then(|| super::folder_search::Walk::start(self.root.clone(), &self.query, options))
            .and_then(Result::ok);
    }

    /// Spend a slice of this frame on the walk, if one is running.
    ///
    /// 6 ms keeps a frame inside its budget while still covering thousands of files a second;
    /// the hits a slice finds are visible immediately, so the list fills in as it goes.
    pub(crate) fn step_search(&mut self) {
        let Some(walk) = self.walk.as_mut() else {
            return;
        };
        let done = walk.step(std::time::Duration::from_millis(6));
        self.results = walk.hits().to_vec();
        if done {
            // The header says how many files the search looked at; without this the last value
            // stayed 0 forever and a finished search reported "N 处匹配 · 0 个文件".
            self.last_files = walk.files_scanned();
            self.walk = None;
        }
    }

    pub(crate) fn search_running(&self) -> bool {
        self.walk.is_some()
    }

    pub(crate) fn files_scanned(&self) -> usize {
        self.walk.as_ref().map_or(self.last_files, |walk| walk.files_scanned())
    }

    pub(crate) fn new(root: PathBuf) -> Self {
        let mut sidebar = Self { root, ..Self::default() };
        let root = sidebar.root.clone();
        sidebar.ensure(&root);
        sidebar
    }

    /// Use the find bar's switches for the next search.
    pub(crate) fn set_options(&mut self, options: super::matcher::Options) {
        self.options = options;
    }

    /// List one directory's entries: folders first, then names.
    fn list(dir: &std::path::Path) -> Vec<TreeNode> {
        // A shortcut to a folder is a folder here: its children come from the target, so it sits
        // in the tree and expands in place instead of turning into a new root.
        let dir = &super::shortcut::folder_target(dir).unwrap_or_else(|| dir.to_path_buf());
        let mut entries = Vec::new();
        if let Ok(read_dir) = std::fs::read_dir(dir) {
            for entry in read_dir.flatten() {
                let mut name = entry.file_name().to_string_lossy().into_owned();
                if name.starts_with('.') {
                    continue;
                }
                let mut is_dir = entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false);
                if !is_dir && super::shortcut::folder_target(&entry.path()).is_some() {
                    is_dir = true;
                    // A folder row shows the folder's name, the way Explorer hides the extension.
                    if let Some(stem) =
                        name.strip_suffix(".lnk").or_else(|| name.strip_suffix(".LNK"))
                    {
                        name = stem.to_owned();
                    }
                }
                entries.push(TreeNode { name, path: entry.path(), is_dir });
            }
        }
        entries.sort_by(|left, right| {
            right
                .is_dir
                .cmp(&left.is_dir)
                .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
        });
        entries
    }

    fn ensure(&mut self, dir: &std::path::Path) {
        if !self.listings.contains_key(dir) {
            self.listings.insert(dir.to_path_buf(), Self::list(dir));
        }
    }
}

impl App {
    /// Whether the sidebar has anything to list. An empty panel is just blank
    /// space beside the text, so the frame collapses it instead.
    pub(crate) fn sidebar_has_content(&self) -> bool {
        self.sidebar.as_ref().is_some_and(|side| {
            std::fs::read_dir(&side.root)
                .map(|mut entries| entries.next().is_some())
                .unwrap_or(false)
        })
    }

    /// Left panel: lazily listed folder tree, click a file to open it.
    pub(crate) fn sidebar_ui(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        ui.painter().rect_filled(rect, 0.0, theme::surface(theme::Surface::Base));
        // A folder search spends a slice of this frame; the results below are what it has.
        if let Some(sidebar) = self.sidebar.as_mut() {
            sidebar.step_search();
        }

        // Search field pinned to the top of the panel.
        let search_rect = egui::Rect::from_min_size(
            rect.min + egui::vec2(6.0, 6.0),
            egui::vec2(rect.width() - 12.0, 26.0),
        );
        let mut search_ui = egui::Ui::new(
            ui.ctx().clone(),
            egui::Id::unique("sidebar-search"),
            egui::UiBuilder::new().max_rect(search_rect),
        );
        search_ui.set_clip_rect(rect);
        let mut query_changed = false;
        if let Some(sidebar) = self.sidebar.as_mut() {
            let response = search_ui.add(
                egui::TextEdit::singleline(&mut sidebar.query)
                    .align(egui::Align2::LEFT_TOP)
                    .frame(theme::field())
                    .id(egui::Id::unique("sidebar-query"))
                    .desired_width(search_rect.width())
                    .hint_text(i18n::t("find-hint")),
            );
            if response.changed() {
                sidebar.typed = Some(std::time::Instant::now());
            }
            // Enter searches at once; otherwise half a second of quiet does it, the same rule
            // the find bar uses. The old code wanted Enter *and* a lost focus at once, which
            // almost never happened together.
            let paused = sidebar
                .typed
                .is_some_and(|at| at.elapsed() >= std::time::Duration::from_millis(500));
            let facts = crate::configure::input_facts::InputFacts::capture(search_ui.ctx());
            query_changed = facts.pressed(egui::Key::Enter) || paused;
            if paused {
                sidebar.typed = None;
            }
        }
        if query_changed {
            let options = self.find_options();
            if let Some(sidebar) = self.sidebar.as_mut() {
                sidebar.set_options(options);
                sidebar.restart_search();
            }
        }

        let query = self
            .sidebar
            .as_ref()
            .map(|sidebar| sidebar.query.trim().to_owned())
            .unwrap_or_default();
        let running = self.sidebar.as_ref().is_some_and(Sidebar::search_running);
        let scanned = self.sidebar.as_ref().map_or(0, Sidebar::files_scanned);
        let results = self
            .sidebar
            .as_ref()
            .map(|sidebar| {
                sidebar
                    .results
                    .iter()
                    .map(|hit| (hit.path.clone(), hit.line, hit.text.clone()))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        // The replace field only means something beside a query, so it appears with one.
        let replace_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left() + 6.0, search_rect.bottom() + 4.0),
            egui::vec2(rect.width() - 12.0, 26.0),
        );
        let replacing = !query.is_empty();
        if replacing {
            self.sidebar_replace_ui(ui, replace_rect);
        }
        let body_top =
            if replacing { replace_rect.bottom() + 4.0 } else { search_rect.bottom() + 4.0 };
        let body_rect = egui::Rect::from_min_max(egui::pos2(rect.left(), body_top), rect.max);

        if !query.is_empty() {
            let mut open_hit: Option<(PathBuf, usize)> = None;
            let mut results_ui = egui::Ui::new(
                ui.ctx().clone(),
                egui::Id::unique("sidebar-results"),
                egui::UiBuilder::new().max_rect(body_rect),
            );
            results_ui.set_clip_rect(rect);
            egui::ScrollArea::vertical()
                .id_salt("sidebar-results-scroll")
                .auto_shrink([false, false])
                .show(&mut results_ui, |ui| {
                    let header = if running {
                        i18n::tf("find-scanning", &[("count", Val::Num(results.len() as f64))])
                    } else if results.is_empty() {
                        i18n::tf("find-none", &[("query", Val::Str(query.to_owned()))])
                    } else {
                        i18n::tf(
                            "find-done",
                            &[
                                ("count", Val::Num(results.len() as f64)),
                                ("files", Val::Num(scanned as f64)),
                            ],
                        )
                    };
                    ui.label(egui::RichText::new(header).size(11.0).color(theme::text3()));
                    for (path, line, text) in &results {
                        let name = path
                            .file_name()
                            .map(|name| name.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        // A name hit has no line to print.
                        let label =
                            if *line == 0 { name.clone() } else { format!("{name}:{line}") };
                        let (row, response) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), 34.0),
                            egui::Sense::click(),
                        );
                        if response.hovered() {
                            ui.painter().rect_filled(
                                row.shrink2(egui::vec2(3.0, 1.0)),
                                theme::radius_sm(),
                                theme::hover(),
                            );
                        }
                        ui.painter().text(
                            row.left_top() + egui::vec2(6.0, 10.0),
                            egui::Align2::LEFT_CENTER,
                            &label,
                            egui::FontId::proportional(11.5),
                            theme::accent(),
                        );
                        ui.painter().text(
                            row.left_top() + egui::vec2(6.0, 24.0),
                            egui::Align2::LEFT_CENTER,
                            text,
                            egui::FontId::proportional(11.0),
                            theme::text2(),
                        );
                        if response.clicked() {
                            open_hit = Some((path.clone(), *line));
                        }
                    }
                });
            if let Some((path, line)) = open_hit {
                self.open(path);
                if let Some(doc) = self.tabs.get(self.active)
                    && let Data::Text(text) = doc.data()
                    && let Some(offset) = text.line_starts.get(line.saturating_sub(1)).copied()
                {
                    self.reveal_byte(offset);
                }
            }
            return;
        }

        let Some(sidebar) = self.sidebar.as_ref() else {
            return;
        };
        let root = sidebar.root.clone();
        let active = self.active_path();
        let mut clicks: Vec<(bool, PathBuf)> = Vec::new();

        let mut tree_ui = egui::Ui::new(
            ui.ctx().clone(),
            egui::Id::unique("sidebar-tree"),
            egui::UiBuilder::new().max_rect(body_rect),
        );
        tree_ui.set_clip_rect(rect);
        egui::ScrollArea::vertical().id_salt("sidebar-scroll").auto_shrink([false, false]).show(
            &mut tree_ui,
            |ui| {
                super::sidebar_tree::draw_tree_row(
                    ui,
                    sidebar,
                    &root,
                    0,
                    active.as_deref(),
                    &mut clicks,
                );
            },
        );

        if clicks.is_empty() {
            return;
        }
        for (is_dir, path) in clicks {
            if is_dir {
                let Some(sidebar) = self.sidebar.as_mut() else {
                    continue;
                };
                if sidebar.expanded.contains(&path) {
                    sidebar.expanded.remove(&path);
                } else {
                    sidebar.expanded.insert(path.clone());
                    sidebar.ensure(&path);
                }
            } else {
                self.open(path);
            }
        }
    }
}

#[cfg(test)]
#[path = "sidebar_tests.rs"]
mod tests;
