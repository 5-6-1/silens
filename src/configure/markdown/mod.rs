//! Markdown as a projection of the file: `pulldown-cmark` parses, and this module lays the
//! result out itself, one run of text at a time, so that every pixel on the page still knows
//! which bytes of the file it came from.
//!
//! What the configuration adds is what makes a preview readable: a reading measure, a toolbar with
//! an outline, document-relative images, in-page search on the drawn text, fences themed to the look.

use super::markdown_outline::{outline, resolve_relative_targets};
use super::{Identity, Parameter, Render, RenderConfigure, View};
use egui::Ui;
use just_open::types::document::{Data, Document, Source};

pub(crate) mod apply;
pub(crate) mod caret;
mod configure;
pub(crate) mod find;
pub(crate) mod flow;
pub(crate) mod flow_code;
pub(crate) mod flow_draw;
pub(crate) mod flow_marker;
pub(crate) mod flow_picture;
pub(crate) mod flow_quote;
pub(crate) mod flow_table;
pub(crate) mod flow_task;
pub(crate) mod format;
pub(crate) mod map;
pub(crate) mod navigation;
pub(crate) mod page;
pub(crate) mod page_frame;
pub(crate) mod page_input;
pub(crate) mod page_keys;
pub(crate) mod select;
pub(crate) mod side;
pub(crate) mod table;
pub(crate) mod task;
pub(crate) mod toolbar;
pub(crate) mod typing;

/// The widest the text column gets, in points: a measure of roughly 70–90 characters.
const MEASURE: f32 = 780.0;

pub struct MarkdownRender {
    /// A heading the reader picked from the outline, applied on the next frame.
    pub(super) pending_jump: Option<String>,
    /// The last find-advance nonce acted on, so one key press moves one match.
    last_find_nonce: u64,
    /// What a find matched and how far down the page each heading sits.
    nav: navigation::Navigation,
    /// A width the reader dragged the outline to, in points.
    outline_width: Option<f32>,
    /// The page's top-level blocks this frame, in screen points, paired with their source bytes.
    /// The block the reader is editing, if any.
    /// Where the page's caret sits in the file, and where this frame laid the runs out.
    page: page::Page,
}

impl Render for MarkdownRender {
    /// A command changed the file, so the page owes the reader a new projection of it.
    fn refreshed(&mut self) {
        self.page.refresh();
    }

    /// The source side is the plain text body, the page side is drawn below; the frame says which.
    fn body(&mut self, ui: &mut Ui, host: &mut dyn crate::configure::Host) -> bool {
        if !host.frame().editable {
            return false;
        }
        host.plain_text_body(ui);
        true
    }

    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        let phase = std::time::Instant::now();
        let mut offset = view.scroll_offset;
        let mut pending = view.scroll_pending;
        // The size the configuration asks for is the page's body size: every other size on the
        // page is a multiple of it, so a reader who picks 13 gets the page the approved one showed.
        let size = view.params.get("size").copied().unwrap_or(13.0);
        let palette = *view.palette;

        // The library follows the ambient text styles; same size as the editor, so no resize.
        {
            // The family comes from the 排版 sheet, the size from the parameter.
            let family = view.font.family.clone();
            let style = ui.style_mut();
            style
                .text_styles
                .insert(egui::TextStyle::Body, egui::FontId::new(size, family.clone()));
            style
                .text_styles
                .insert(egui::TextStyle::Small, egui::FontId::new(size * 0.85, family.clone()));
            // Code keeps the body's family: the reader chose one face for this configuration.
            style.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::new(size, family));
            // A link has to look like something you can touch.
            style.visuals.hyperlink_color = palette.accent;
            // The fence has to look like a surface of its own, so it takes the code colour.
            style.visuals.extreme_bg_color = palette.code_surface();
            // A fence is drawn by a `TextEdit`, which prefers `text_edit_bg_color`: say it so a
            // theme pack that sets the other one cannot lose the surface.
            style.visuals.text_edit_bg_color = Some(palette.code_surface());
            // 1.5 line height, measured off Zed and Quick Look; block margins carry the gap,
            // so the flow adds no vertical spacing of its own.
            style.spacing.item_spacing = egui::vec2(size * 0.35, 0.0);
            // Grid rows (tables) take their minimum height from interact_size.
            style.spacing.interact_size.y = size * 0.82;
        }

        // The fence's painter reads the surface from the context, not from the style above.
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
        // The outline needs each heading's name and anchor; the page itself is laid out from the
        // bytes above, so nothing is rewritten to carry anchors into the text.
        let outline = outline(&markdown);

        let query = view.query.to_owned();
        // The page answers its own find: a match is a byte range of the file, and the runs covering
        // that range are where it was drawn. The library that used to record matches no longer
        // draws this page, so its record could never be shown.
        let fresh_search = self.nav.search(&blocks_of, &query);
        // Where the reader asked to be taken this frame, if anywhere.
        let mut wanted: Option<f32> = match fresh_search {
            true => self.nav.match_offset(self.page.rects()),
            false => None,
        };
        // Enter / Shift+Enter in the find bar: move the *visible* match, which is what makes
        // finding feel like finding rather than just counting.
        let (nonce, delta) = view.find_advance;
        if nonce != self.last_find_nonce {
            self.last_find_nonce = nonce;
            if delta != 0 {
                self.nav.advance(delta);
            }
            if self.nav.found() {
                wanted = self.nav.match_offset(self.page.rects());
            }
        }
        if let Some(y) = self.pending_jump.take().and_then(|id| {
            outline
                .iter()
                .position(|heading| heading.id == id)
                .and_then(|index| self.nav.heading(index))
        }) {
            wanted = Some(y);
        }
        if let Some(y) = wanted {
            offset = y.max(0.0);
            pending = true;
        }

        // The outline takes the left margin, the way a preview does it: the space is no
        // longer wasted, and the text keeps its reading measure.
        // `offset` is last frame's scroll; the wheel delta of this frame closes the gap.
        let look_ahead = ui.input(|input| input.smooth_scroll_delta.y);
        let current = self
            .nav
            .chapter(offset - look_ahead)
            .and_then(|index| outline.get(index).map(|heading| heading.id.clone()));
        let total = ui.available_width();
        let default_width =
            if outline.len() > 1 { (total * 0.24).clamp(150.0, 260.0) } else { 0.0 };
        let mut outline_width = self.outline_width.unwrap_or(default_width);
        if outline.is_empty() || outline.len() < 2 {
            outline_width = 0.0;
        }
        let column = MEASURE.min((total - outline_width - 40.0).max(280.0));
        let pad = ((total - outline_width - column) / 2.0).max(0.0);

        let mut area = egui::ScrollArea::vertical().id_salt("markdown-view");
        if pending {
            area = area.vertical_scroll_offset(offset);
        }
        let mut scrolled = 0.0;
        let mut origin_seen: Option<egui::Pos2> = None;
        ui.horizontal_top(|ui| {
            if outline_width > 0.0 {
                self.outline_panel(ui, outline_width, &palette, &outline, current.as_deref());
                // A divider the reader can drag: the panel is a column, not a modal.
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
                let start = ui.cursor().min;
                // The measure is the child's `max_rect`; that is what a label wraps against.
                let column_rect = egui::Rect::from_min_size(
                    ui.cursor().min,
                    egui::vec2(column, ui.available_height().max(1600.0)),
                );
                let bottom = ui
                    .scope_builder(egui::UiBuilder::new().max_rect(column_rect), |ui| {
                        // The fence reads the style of the ui it is drawn into, and the viewer
                        // builds its own children; setting the surface here is what reaches them.
                        ui.style_mut().visuals.extreme_bg_color = palette.code_surface();
                        ui.style_mut().visuals.text_edit_bg_color = Some(palette.code_surface());
                        let origin = ui.next_widget_position();
                        let blocks = map::blocks(&blocks_of);
                        // Furniture belongs below the labels. The previous pass has the rectangles
                        // egui really allocated; estimating a second layout here would put a table's
                        // band and rules somewhere other than its cells.
                        flow::furnish(ui, &blocks, self.page.rects(), &palette);
                        // The matches go under the text for the same reason the furniture does:
                        // a band has to be behind the glyphs it marks, never over them.
                        for (rect, current) in self.nav.bands(self.page.rects()) {
                            let colour = match current {
                                true => palette.find_current(),
                                false => palette.find_hit(),
                            };
                            ui.painter().rect_filled(rect.expand(1.0), 2.0, colour);
                        }
                        // Our own flow draws the page: every run is a widget, so its rectangle is the
                        // one egui allocated, and a point on the page is a byte of the file.
                        let sheet = flow::Sheet {
                            source: &blocks_of,
                            width: column,
                            family: view.font.family.clone(),
                            body: size,
                            origin,
                            palette: &palette,
                            directory: directory.as_deref(),
                        };
                        // The selection is laid under the words: a band painted after the runs
                        // hides the text it selects. Its rectangles are last frame's, which is
                        // what the runs of this frame are about to cover.
                        caret::underlay(
                            ui.painter(),
                            self.page.rects(),
                            &blocks_of,
                            self.page.selection(view.caret, view.selection),
                            &palette,
                        );
                        // Two passes, one page: a projection laid out again when something asked
                        // for it, and a plain repaint of the shapes the last one made while the
                        // reader is only typing. Re-laying out on every keystroke reflowed the
                        // page under the caret, which is what made typing feel unlike a notebook.
                        let projected = self.page.wants_layout();
                        let laid = match projected {
                            true => flow_draw::laid(ui, &sheet, &blocks),
                            false => {
                                flow_draw::paint(ui, self.page.rects(), &sheet);
                                self.page.rects().to_vec()
                            }
                        };
                        let bottom =
                            laid.iter().map(|drawn| drawn.rect.bottom()).fold(origin.y, f32::max);
                        self.nav.record(&blocks, &laid, origin);
                        // Only a real projection becomes what the page believes it is showing. A
                        // repaint hands the same rectangles back; claiming the file's new text on
                        // top of them is what would hide that the picture is out of date.
                        if projected {
                            self.page.place(laid, &blocks_of);
                        } else {
                            self.page.keep(laid);
                        }
                        origin_seen = Some(origin);
                        bottom
                    })
                    .inner;
                page_frame::report(ui, &self.page, &blocks_of, start, bottom, &palette);
            });
            scrolled = scroll.state.clamped_offset().y;
        });
        if let Some(origin) = origin_seen {
            // The page's own geometry, so a click and the caret speak file bytes.
            let typed = self.page.frame(
                ui,
                &blocks_of,
                column,
                view.font.family.clone(),
                origin,
                &palette,
                size,
                view.caret,
                view.selection,
            );
            // The page asks for the editor's caret to move; it never moves one of its own.
            view.commands.extend(typed);
        }
        view.scroll_offset = scrolled;
        self.nav.scrolled(scrolled);
        view.reached_end = true;
        let ms = phase.elapsed().as_secs_f64() * 1000.0;
        if std::env::var_os("JUST_OPEN_TIMING").is_some() && ms > 3.0 {
            eprintln!("[markdown] draw={ms:.1} ms runs={}", self.page.rects().len());
        }
    }

    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }
}

pub use self::configure::MarkdownConfigure;

#[cfg(test)]
#[path = "page_rhythm_tests.rs"]
mod rhythm_tests;
