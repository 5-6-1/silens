//! The folder sidebar: listings, search, and the tree rows.

use crate::*;

/// Left panel state: root plus lazily listed / expanded directories.
#[derive(Default)]
/// One search hit inside the sidebar root.
pub(crate) struct SearchHit {
    path: PathBuf,
    line: usize,
    text: String,
}

/// One row of the folder tree.
pub(crate) struct TreeNode {
    pub(crate) name: String,
    pub(crate) path: PathBuf,
    pub(crate) is_dir: bool,
}

#[derive(Default)]
pub(crate) struct Sidebar {
    root: PathBuf,
    query: String,
    results: Vec<SearchHit>,
    pub(crate) expanded: std::collections::HashSet<PathBuf>,
    pub(crate) listings: std::collections::HashMap<PathBuf, Vec<TreeNode>>,
}

impl Sidebar {
    /// Case-insensitive substring search under the root. Bounded so a huge tree
    /// cannot stall the UI: depth 12, files up to 1 MB, at most 200 hits.
    fn search(&self) -> Vec<SearchHit> {
        let query = self.query.trim().to_lowercase();
        if query.is_empty() {
            return Vec::new();
        }
        let mut hits = Vec::new();
        let mut stack = vec![(self.root.clone(), 0usize)];
        while let Some((dir, depth)) = stack.pop() {
            if depth > 12 || hits.len() >= 200 {
                break;
            }
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.starts_with('.') || name == "target" || name == "node_modules" {
                    continue;
                }
                let Ok(kind) = entry.file_type() else {
                    continue;
                };
                if kind.is_dir() {
                    stack.push((path, depth + 1));
                    continue;
                }
                let Ok(meta) = entry.metadata() else {
                    continue;
                };
                if meta.len() > 1024 * 1024 {
                    continue;
                }
                let Ok(bytes) = std::fs::read(&path) else {
                    continue;
                };
                let Ok(text) = std::str::from_utf8(&bytes) else {
                    continue;
                };
                for (index, line) in text.lines().enumerate() {
                    if line.to_lowercase().contains(&query) {
                        hits.push(SearchHit {
                            path: path.clone(),
                            line: index + 1,
                            text: line.trim().chars().take(80).collect(),
                        });
                        if hits.len() >= 200 {
                            return hits;
                        }
                    }
                }
            }
        }
        hits
    }

    pub(crate) fn new(root: PathBuf) -> Self {
        let mut sidebar = Self { root, ..Self::default() };
        let root = sidebar.root.clone();
        sidebar.ensure(&root);
        sidebar
    }

    fn list(dir: &std::path::Path) -> Vec<TreeNode> {
        let mut entries = Vec::new();
        if let Ok(read_dir) = std::fs::read_dir(dir) {
            for entry in read_dir.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.starts_with('.') {
                    continue;
                }
                let is_dir = entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false);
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
        ui.painter().rect_filled(rect, 0.0, theme::chrome());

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
                    .frame(theme::field())
                    .id(egui::Id::unique("sidebar-query"))
                    .desired_width(search_rect.width())
                    .hint_text("在文件夹中搜索"),
            );
            query_changed = response.lost_focus()
                && search_ui.input(|input| input.key_pressed(egui::Key::Enter));
        }
        if query_changed && let Some(sidebar) = self.sidebar.as_mut() {
            let hits = sidebar.search();
            sidebar.results = hits;
        }

        let query = self
            .sidebar
            .as_ref()
            .map(|sidebar| sidebar.query.trim().to_owned())
            .unwrap_or_default();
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

        let body_rect =
            egui::Rect::from_min_max(egui::pos2(rect.left(), search_rect.bottom() + 4.0), rect.max);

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
                    ui.label(
                        egui::RichText::new(if results.is_empty() {
                            format!("没有找到「{query}」")
                        } else {
                            format!("{} 处匹配", results.len())
                        })
                        .size(11.0)
                        .color(theme::text3()),
                    );
                    for (path, line, text) in &results {
                        let name = path
                            .file_name()
                            .map(|name| name.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        let label = format!("{name}:{line}");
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
