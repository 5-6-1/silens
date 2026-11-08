//! Markdown rendering through `egui_commonmark`, which renders CommonMark with
//! `pulldown-cmark` for parsing and egui for layout.
//!
//! This replaces a hand-written block parser and painter: task lists, tables
//! with alignment, nested lists, code fences with syntax highlighting, footnotes
//! and inline emphasis all come from the library.
//!
//! What the configuration adds on top is what makes a preview readable rather than merely
//! correct: a reading measure (text that spans a 1900-point window is not a page), a toolbar
//! with an outline, document-relative images, in-page search that matches the drawn text, and
//! code fences themed to the appearance.

use egui::Ui;
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

use super::markdown_outline::{Heading, resolve_relative_targets, with_outline};
use super::{Identity, Parameter, Render, RenderConfigure, View};
use just_open::types::document::{Data, Document, Source};

/// The widest the text column gets, in points. A measure of roughly 70–90 characters is what
/// every reader, and every quick-look preview, settles on.
const MEASURE: f32 = 780.0;

pub struct MarkdownRender {
    cache: CommonMarkCache,
    /// A heading the reader picked from the outline, applied on the next frame.
    pending_jump: Option<String>,
    /// The last find-advance nonce acted on, so one key press moves one match.
    last_find_nonce: u64,
    /// A width the reader dragged the outline to, in points.
    outline_width: Option<f32>,
    /// The query and document size the last search scan ran for: a full regex scan per frame
    /// would be wasteful on a large document.
    last_search: Option<(String, u64)>,
}

impl Render for MarkdownRender {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        let offset = view.scroll_offset;
        let pending = view.scroll_pending;
        let size = view.params.get("size").copied().unwrap_or(14.0);
        let palette = *view.palette;

        // The library follows the ambient text styles, so scaling them is all the "body size"
        // parameter has to do. Same size as the editor, so switching sides does not resize.
        {
            // The family comes from the configuration (the 排版 sheet), the size from the
            // parameter: pinning `proportional` here is why the font picker did nothing on the
            // render side.
            let family = view.font.family.clone();
            let style = ui.style_mut();
            style
                .text_styles
                .insert(egui::TextStyle::Body, egui::FontId::new(size, family.clone()));
            style
                .text_styles
                .insert(egui::TextStyle::Small, egui::FontId::new(size * 0.85, family.clone()));
            // Code uses the same family as the body: with a monospace body that is a
            // monospace fence, with a serif body it is a serif one. The reader chose a
            // face for this configuration; the code block is part of the page.
            style
                .text_styles
                .insert(egui::TextStyle::Monospace, egui::FontId::new(size * 0.92, family));
            // Links need to look like something you can touch, in both appearances.
            style.visuals.hyperlink_color = palette.accent;
            // 1.5 line height, as measured off Zed and Quick Look (48 px pitch on a 32 px
            // glyph). Block spacing is what makes the page read as a page: a paragraph
            // breathes 0.75 em from the next, and a heading is separated from the block
            // above it by the space its rule already provides.
            // Blocks carry their own margins now (paragraph, heading, list, code block), so the
            // flow adds no vertical gap of its own.
            style.spacing.item_spacing = egui::vec2(size * 0.35, 0.0);
            // Grid rows (tables) take their minimum height from interact_size.
            style.spacing.interact_size.y = size * 0.82;
        }

        let (markdown, directory) = {
            let Data::Text(text) = view.doc.data() else {
                ui.label("not a text document");
                return;
            };
            let directory = match view.doc.source() {
                Source::Direct(path) => path.parent().map(|parent| parent.to_path_buf()),
                _ => None,
            };
            (text.text.clone(), directory)
        };
        // A document's own folder is the base for its relative images: without this, every
        // `![](images/a.png)` looked in the process's working directory and came up blank.
        let markdown = match &directory {
            Some(directory) => resolve_relative_targets(&markdown, directory),
            None => markdown,
        };
        // The outline needs ids, and the viewer needs those same ids to scroll to them.
        let (markdown, outline) = with_outline(&markdown);

        let query = view.query.to_owned();
        let page = ui.make_persistent_id(("markdown", view.doc.size()));
        let search_key = (query.clone(), view.doc.size());
        if query.is_empty() {
            self.last_search = None;
        } else if self.last_search.as_ref() != Some(&search_key) {
            // `update_search_matches(id, content)` searches the cache's own `search_query`
            // *inside* `content`. Passing the query as the content — what this used to do —
            // searches the query for itself: one match, a plausible count, no navigation.
            let stored = self.cache.search_query_mut(&page);
            if *stored != query {
                *stored = query.clone();
            }
            self.cache.update_search_matches(&page, &markdown);
            self.last_search = Some(search_key);
        }
        // Enter / Shift+Enter in the find bar: move the *visible* match, which is what makes
        // finding feel like finding rather than just counting. The library scrolls to it.
        let (nonce, delta) = view.find_advance;
        if nonce != self.last_find_nonce {
            self.last_find_nonce = nonce;
            if delta != 0 {
                self.cache.go_to_match(&page, delta as isize);
            }
        }
        if let Some(id) = self.pending_jump.take() {
            self.cache.scroll_to_heading(&page, Some(id));
        }

        // The outline takes the left margin, the way a preview does it: the space is no
        // longer wasted, and the text keeps its reading measure.
        // `offset` is last frame's scroll; the wheel delta of this frame closes the gap.
        let look_ahead = ui.input(|input| input.smooth_scroll_delta.y);
        let current = self.cache.heading_positions(&page).and_then(|positions| {
            let ys: Vec<f32> = outline
                .iter()
                .map(|heading| positions.get(&heading.id).copied().unwrap_or(f32::MAX))
                .collect();
            chapter_index(&ys, offset - look_ahead).map(|index| outline[index].id.clone())
        });
        let total = ui.available_width();
        let default_width =
            if outline.len() > 1 { (total * 0.24).clamp(150.0, 260.0) } else { 0.0 };
        let mut outline_width = self.outline_width.unwrap_or(default_width);
        if outline.is_empty() || outline.len() < 2 {
            outline_width = 0.0;
        }
        let column = MEASURE.min((total - outline_width - 40.0).max(280.0));
        let pad = ((total - outline_width - column) / 2.0).max(0.0);

        let mut viewer = CommonMarkViewer::new()
            // `default_width` is what paragraphs wrap at; the ui's own width is not enough,
            // which is why a 780-point column still produced full-width paragraphs.
            .default_width(Some(column as usize))
            .max_image_width(Some(column as usize))
            .show_alt_text_on_hover(true)
            .enable_scroll_to_heading(true)
            .search_match_color(palette.find_hit())
            .search_active_match_color(palette.find_current());
        // A dark window must not get a light code fence, so the theme follows the palette.
        viewer = if crate::theme::is_dark() {
            viewer.syntax_theme_dark("base16-ocean.dark")
        } else {
            viewer.syntax_theme_light("InspiredGitHub")
        };

        let mut area = egui::ScrollArea::vertical().id_salt("markdown-view");
        if pending {
            area = area.vertical_scroll_offset(offset);
        }
        let mut scrolled = 0.0;
        ui.horizontal_top(|ui| {
            if outline_width > 0.0 {
                self.outline_panel(ui, outline_width, &palette, &outline, current.as_deref());
                // A divider that can be dragged: the panel is a column of the page, not a
                // modal, so its width belongs to the reader.
                let (rect, response) = ui.allocate_exact_size(
                    egui::vec2(7.0, ui.available_height().max(400.0)),
                    egui::Sense::drag(),
                );
                let mid = rect.center().x;
                ui.painter().rect_filled(
                    egui::Rect::from_min_size(
                        egui::pos2(mid - 0.5, rect.top()),
                        egui::vec2(1.0, rect.height()),
                    ),
                    0.0,
                    if response.hovered() || response.dragged() {
                        palette.accent
                    } else {
                        palette.border
                    },
                );
                if response.hovered() || response.dragged() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                }
                if response.dragged() {
                    let width = (outline_width + response.drag_delta().x).clamp(120.0, total * 0.5);
                    self.outline_width = Some(width);
                }
            }
            ui.add_space(pad);
            let scroll = area.auto_shrink([false, false]).show(ui, |ui| {
                // The measure is the child's `max_rect`: that rectangle, not the allocated
                // size, is what a label wraps against.
                let column_rect = egui::Rect::from_min_size(
                    ui.cursor().min,
                    egui::vec2(column, ui.available_height().max(1600.0)),
                );
                ui.scope_builder(egui::UiBuilder::new().max_rect(column_rect), |ui| {
                    viewer.show_with_id(page, ui, &mut self.cache, &markdown);
                });
            });
            scrolled = scroll.state.clamped_offset().y;
        });
        view.scroll_offset = scrolled;
        view.reached_end = true;
    }

    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }
}

/// The last heading at or above the viewport top; an unknown position is `f32::MAX` and cannot
/// be current. Before the first heading the document's own title answers, hence index 0.
pub(crate) fn chapter_index(heading_ys: &[f32], scroll: f32) -> Option<usize> {
    if heading_ys.is_empty() {
        return None;
    }
    let mut index = 0;
    for (position, y) in heading_ys.iter().enumerate() {
        if *y <= scroll {
            index = position;
        }
    }
    Some(index)
}

impl MarkdownRender {
    /// A table of contents, the way a preview shows it: a fixed column on the left.
    ///
    /// It replaces both the empty margin and the old dropdown: the shape of the document is
    /// visible without opening anything, and a click jumps to the heading.
    fn outline_panel(
        &mut self, ui: &mut Ui, width: f32, palette: &crate::theme::Palette, outline: &[Heading],
        current: Option<&str>,
    ) {
        ui.vertical(|ui| {
            ui.set_width(width);
            // Quick Look's Contents: a heading with weight, a rule under it, then a list whose
            // rows are far enough apart to read at a glance.
            let body = egui::TextStyle::Body.resolve(ui.style()).size;
            ui.add_space(6.0);
            ui.label(egui::RichText::new("Contents").size(body + 3.0).strong().color(palette.text));
            ui.add_space(6.0);
            let (rule, _) = ui.allocate_exact_size(egui::vec2(width, 1.0), egui::Sense::hover());
            ui.painter().rect_filled(rule, 0.0, palette.border);
            ui.add_space(8.0);

            egui::ScrollArea::vertical()
                .id_salt("markdown-outline")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for heading in outline {
                        let depth = heading.level.saturating_sub(1) as f32;
                        // Quick Look steps in per level and keeps one size; only weight and
                        // colour change, so the list reads as one column of text.
                        let indent = 8.0 + depth * 14.0;
                        let panel_left = ui.min_rect().left();
                        let here = current == Some(heading.id.as_str());
                        let mut text = egui::RichText::new(&heading.text).size(body);
                        text = if here {
                            text.strong().color(palette.accent)
                        } else {
                            text.color(palette.text)
                        };
                        // The row is interactive like a link: a hover highlight painted behind
                        // the text (the shape is reserved first) and a pointing hand.
                        let highlight = ui.painter().add(egui::Shape::Noop);
                        let row = ui.horizontal_top(|ui| {
                            ui.add_space(indent);
                            // Wrap instead of truncating: a contents entry is a sentence, and
                            // the current one gets a bar on the left, like the reference.
                            let _bar = ui.allocate_space(egui::vec2(3.0, 1.0));
                            let response = ui.add(egui::Label::new(text).wrap().selectable(false));
                            if here {
                                ui.painter().rect_filled(
                                    egui::Rect::from_min_size(
                                        egui::pos2(panel_left, response.rect.top()),
                                        egui::vec2(3.0, response.rect.height()),
                                    ),
                                    0.0,
                                    palette.accent,
                                );
                            }
                            response
                        });
                        let hit = ui.interact(
                            row.response.rect,
                            ui.scope_id().with(&heading.id),
                            egui::Sense::click(),
                        );
                        if hit.hovered() {
                            ui.painter().set(
                                highlight,
                                egui::Shape::rect_filled(
                                    row.response.rect.expand2(egui::vec2(4.0, 2.0)),
                                    3.0,
                                    palette.hover,
                                ),
                            );
                        }
                        let hit = hit.on_hover_cursor(egui::CursorIcon::PointingHand);
                        if hit.clicked() {
                            self.pending_jump = Some(heading.id.clone());
                        }
                        // Generous pitch: the reference leaves a clear gap between entries.
                        ui.add_space(14.0);
                    }
                });
        });
    }
}

/// Claims the Markdown suffixes.
#[derive(Clone, Copy, Debug, Default)]
pub struct MarkdownConfigure;

impl Identity for MarkdownConfigure {
    fn name(&self) -> &'static str {
        "Markdown"
    }

    fn suit(&self) -> &'static [&'static str] {
        &["md", "markdown", "mdx"]
    }
}

impl RenderConfigure for MarkdownConfigure {
    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(MarkdownRender {
            cache: CommonMarkCache::default(),
            pending_jump: None,
            last_find_nonce: 0,
            outline_width: None,
            last_search: None,
        }))
    }

    fn parameters(&self) -> Vec<Parameter> {
        super::typography_parameters()
    }
}
