//! Markdown rendering through `egui_commonmark`: `pulldown-cmark` parses, egui lays it out.
//!
//! This replaces a hand-written block parser and painter: task lists, tables
//! with alignment, nested lists, code fences with syntax highlighting, footnotes
//! and inline emphasis all come from the library.
//!
//! What the configuration adds is what makes a preview readable: a reading measure, a toolbar with
//! an outline, document-relative images, in-page search on the drawn text, fences themed to the look.

use egui::Ui;
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

use super::markdown_outline::{resolve_relative_targets, with_outline};
use super::{Identity, Parameter, Render, RenderConfigure, View};
use just_open::types::document::{Data, Document, Source};

mod configure;
pub(crate) mod format;
pub(crate) mod map;
pub(crate) mod session;
pub(crate) mod side;
pub(crate) mod table;
pub(crate) mod task;
pub(crate) mod toolbar;

/// The widest the text column gets, in points. A measure of roughly 70–90 characters is what
/// every reader, and every quick-look preview, settles on.
const MEASURE: f32 = 780.0;

pub struct MarkdownRender {
    pub(super) cache: CommonMarkCache,
    /// A heading the reader picked from the outline, applied on the next frame.
    pub(super) pending_jump: Option<String>,
    /// The last find-advance nonce acted on, so one key press moves one match.
    last_find_nonce: u64,
    /// A width the reader dragged the outline to, in points.
    outline_width: Option<f32>,
    /// The query and document size the last search scan ran for: a full regex scan per frame
    /// would be wasteful on a large document.
    last_search: Option<(String, u64)>,
    /// Which appearance the editor's syntax theme was installed for, if any: a window can be
    /// switched between light and dark while a document is open.
    theme_for_dark: Option<bool>,
    /// The page's top-level blocks this frame, in screen points, paired with their source bytes.
    blocks: Vec<session::BlockBox>,
    /// The block the reader is editing, if any.
    editing: Option<session::Editing>,
}

impl Render for MarkdownRender {
    /// The source side is the plain text body, the page side is drawn below; the frame says which.
    fn body(&mut self, ui: &mut Ui, host: &mut dyn crate::configure::Host) -> bool {
        if !host.frame().editable {
            return false;
        }
        host.plain_text_body(ui);
        true
    }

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
            style.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::new(size, family));
            // Links need to look like something you can touch, in both appearances.
            style.visuals.hyperlink_color = palette.accent;
            // The fence is the one block that has to look like a surface of its own; egui's
            // `extreme_bg_color` is a darker card, which on a dark palette is the page again.
            style.visuals.extreme_bg_color = palette.code_surface();
            // A fence is drawn by a `TextEdit`, and that one reads `text_edit_bg_color` — which
            // defaults to `extreme_bg_color` but only if nobody has set it. Say it outright so the
            // surface survives a theme pack that sets the other one.
            style.visuals.text_edit_bg_color = Some(palette.code_surface());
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

        // The fence's painter reads the surface from the context rather than from the style:
        // the ambient style a block is drawn with is not the one the scope above edited.
        ui.ctx().data_mut(|data| {
            data.insert_temp(egui::Id::unique("just-open/code-surface"), palette.code_surface());
        });

        let (markdown, directory) = {
            // The buffer is the truth: `view.source` carries the tab's live text, so the page shows
            // what was typed rather than what was last read from disk. Only a document with no
            // buffer falls back to the file's own text.
            let live = view.source.map(str::to_owned);
            let text = match (live, view.doc.data()) {
                (Some(text), _) => text,
                (None, Data::Text(text)) => text.text.clone(),
                (None, _) => {
                    ui.label("not a text document");
                    return;
                }
            };
            let directory = match view.doc.source() {
                Source::Direct(path) => path.parent().map(|parent| parent.to_path_buf()),
                _ => None,
            };
            (text, directory)
        };
        // The bytes the page's blocks are ranges of: the live text, before any rewriting below
        // (`resolve_relative_targets`, `with_outline`) that would shift every offset.
        let blocks_of = markdown.clone();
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
        // A fence is code, so it is highlighted the way the editor highlights a file: the very
        // theme the default configuration uses, not a second palette chosen for the preview.
        let dark = crate::theme::is_dark();
        if self.theme_for_dark != Some(dark) {
            let themes = two_face::theme::extra();
            let name = if dark {
                two_face::theme::EmbeddedThemeName::MonokaiExtended
            } else {
                two_face::theme::EmbeddedThemeName::MonokaiExtendedLight
            };
            self.cache.add_syntax_theme("just-open", themes.get(name).clone());
            self.theme_for_dark = Some(dark);
        }
        viewer = viewer.syntax_theme_dark("just-open").syntax_theme_light("just-open");

        let mut area = egui::ScrollArea::vertical().id_salt("markdown-view");
        if pending {
            area = area.vertical_scroll_offset(offset);
        }
        let mut scrolled = 0.0;
        // Where the page's content starts and what the viewer recorded about its blocks. The
        // boundaries are virtual (relative to the content origin), so the origin is what turns
        // them into screen rectangles a click can be tested against.
        let mut captured: session::Recorded = None;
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
                    // The fence reads the style of the ui it is drawn into, and the viewer
                    // builds its own children; setting the surface here is what reaches them.
                    ui.style_mut().visuals.extreme_bg_color = palette.code_surface();
                    ui.style_mut().visuals.text_edit_bg_color = Some(palette.code_surface());
                    let origin = ui.next_widget_position();
                    viewer.show_with_id(page, ui, &mut self.cache, &markdown);
                    let points = egui_commonmark::viewer_cache(&mut self.cache, &page)
                        .split_points
                        .iter()
                        .map(|point| (point.src_span.clone(), point.vstart, point.vend))
                        .collect::<Vec<_>>();
                    captured = Some((origin, points));
                });
            });
            scrolled = scroll.state.clamped_offset().y;
        });
        let font = egui::FontId::new(size, view.font.family.clone());
        let mono = egui::FontId::monospace(size);
        session::track(&mut self.blocks, &blocks_of, &captured);
        let clicked = session::click(
            &self.blocks,
            &mut self.editing,
            ui,
            view.source,
            font.clone(),
            mono.clone(),
        );
        view.commands.extend(session::command(&clicked));
        if let Some(editing) = self.editing.as_mut() {
            match session::show(ui, editing, &palette, font, mono) {
                session::Outcome::Commit => {
                    let editing = self.editing.take().expect("checked just above");
                    let changed =
                        blocks_of.get(editing.span.clone()) != Some(editing.text.as_str());
                    if changed {
                        view.commands.push(crate::configure::Command::Edit {
                            span: editing.span,
                            text: editing.text,
                        });
                    }
                }
                session::Outcome::Cancel => self.editing = None,
                session::Outcome::Nothing => {}
            }
        }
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

/// Claims the Markdown suffixes.
#[derive(Clone, Copy, Debug, Default)]
pub struct MarkdownConfigure;

impl Identity for MarkdownConfigure {
    fn name(&self) -> &'static str {
        "Markdown"
    }

    /// A Markdown file is edited: its body is a page, which is a rendering of the same bytes, and an
    /// editable configuration always renders. Two properties, no third.
    fn aspect(&self) -> crate::configure::Aspect {
        crate::configure::Aspect::Edit
    }

    fn suit(&self) -> &'static [&'static str] {
        &["md", "markdown", "mdx"]
    }
}
