//! Markdown as a projection of the file: `pulldown-cmark` parses, and this module lays it out one
//! run at a time, so every pixel knows the source bytes behind it: a measure, an outline, in-page
//! search on the drawn text, and fences themed to the look.

use super::markdown_outline::{outline, resolve_relative_targets};
use super::{Identity, Parameter, Render, RenderConfigure, View};
use egui::Ui;
use silens::types::document::Document;

include!("children.rs");

pub struct MarkdownRender {
    /// The link dialog, while it is up. It belongs to this tab's configuration session.
    pub(super) link_ask: Option<side::LinkAsk>,
    /// A picture dialog wrote through the host: the next frame projects the file again.
    pub(super) picture_refresh: bool,
    /// A heading the reader picked from the outline, applied on the next frame.
    pub(super) pending_jump: Option<String>,
    /// The last find-advance nonce acted on, so one key press moves one match.
    last_find_nonce: u64,
    /// What a find matched and how far down the page each heading sits.
    pub(super) nav: navigation::Navigation,
    /// A width the reader dragged the outline to, in points.
    pub(super) outline_width: Option<f32>,
    /// The last projection: its runs, where they landed, and the text it was made from.
    pub(super) page: page::Page,
    /// The blocks of the last text parsed, so a frame that changes no byte parses nothing.
    pub(super) blocks: blocks_cache::Blocks,
    /// The language fields of fences on this page: buffers, focus hand-back and committed edits.
    code_rows: flow_code_row::CodeRows,
    /// The offset a drag on this page's rail asked for.
    rail: super::scroll_rail::Pending,
}

impl MarkdownRender {
    /// A fresh Markdown session: no dialog, no projection and no navigation yet.
    pub(crate) fn new() -> Self {
        MarkdownRender {
            link_ask: None,
            picture_refresh: false,
            pending_jump: None,
            last_find_nonce: 0,
            nav: navigation::Navigation::default(),
            outline_width: None,
            page: page::Page::new(),
            blocks: blocks_cache::Blocks::new(),
            code_rows: Default::default(),
            rail: Default::default(),
        }
    }

    /// Remember the width the reader dragged the outline to.
    pub(super) fn set_outline_width(&mut self, width: f32) {
        self.outline_width = Some(width);
    }

    /// The page's own area: what is left of the row after the outline and the margin.
    fn page_area(ui: &mut Ui, total: f32, pad: f32) -> Ui {
        // From where the layout already stands (the left air has been spent), not from the row's
        // edge: a page that ignored its own margin would start hard against the window.
        let rect = egui::Rect::from_min_size(
            ui.cursor().min,
            egui::vec2((total + pad).max(1.0), ui.max_rect().height()),
        );
        let mut page = ui.new_child(
            egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)),
        );
        page.set_clip_rect(rect);
        page
    }
}

impl Render for MarkdownRender {
    /// A command changed the file, so the page owes the reader a new projection of it.
    fn refreshed(&mut self) {
        self.page.refresh();
    }

    /// Typing shows the words at once; the markup they spell out waits for 「刷新」.
    fn typed(&mut self, span: std::ops::Range<usize>, len: usize) {
        self.page.typed(span, len);
    }

    /// The page owes a projection it has not been able to draw yet.
    fn wants_repaint(&self) -> bool {
        self.page.wants_layout()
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
        // The dialog writes through the host, not a command: nothing else would tell the page.
        if std::mem::take(&mut self.picture_refresh) {
            self.page.refresh();
        }
        let phase = std::time::Instant::now();
        let mut offset = view.scroll_offset;
        let mut pending = view.scroll_pending;
        // The size the configuration asks for is the page's body size: every other size on the
        // page is a multiple of it, so a reader who picks 13 gets the page the approved one showed.
        let size = view.params.get("size").copied().unwrap_or(13.0);
        let palette = *view.palette;

        style::apply(ui, size, &view.font.family, &palette);

        let Some((text, directory)) = source_text::page_text(view, ui) else { return };
        // The bytes the page's blocks are ranges of: the live text, before any rewriting below
        // (`resolve_relative_targets`, `with_outline`) that would shift every offset.
        let blocks_of: &str = &text;
        // A document's own folder is the base for its relative images: without this, every
        // `![](images/a.png)` looked in the process's working directory and came up blank.
        let markdown: std::borrow::Cow<'_, str> = match &directory {
            Some(directory) => resolve_relative_targets(blocks_of, directory),
            None => std::borrow::Cow::Borrowed(blocks_of),
        };
        // The outline needs each heading's name and anchor; the page itself is laid out from the
        // bytes above, so nothing is rewritten to carry anchors into the text.
        let outline = outline(&markdown);

        // The page answers its own find: a match is a byte range of the file, and the runs covering
        // that range are where it was drawn. The library that used to record matches no longer
        // draws this page, so its record could never be shown.
        let wanted = self.nav.wanted(
            blocks_of,
            &view.query,
            view.find_advance,
            &mut self.last_find_nonce,
            self.pending_jump.take().as_deref(),
            &outline,
            self.page.rects(),
        );
        if let Some(y) = wanted {
            offset = y.max(0.0);
            pending = true;
        }

        // The outline takes the left margin, the way a preview does it: the shape of the document
        // is visible without opening anything, and a click jumps to the heading.
        let look_ahead = ui.input(|input| input.smooth_scroll_delta.y);
        let current = self
            .nav
            .chapter(offset - look_ahead)
            .and_then(|index| outline.get(index).map(|heading| heading.id.clone()));
        let total = ui.available_width();
        let outline_on = view.params.get("outline").copied().unwrap_or(1.0) >= 0.5;
        let (outline_width, column, pad) = self.widths(total, &outline, outline_on);

        // The body's own rect: the page may be drawn wider than the window, and the bar belongs
        // on the edge of what is on screen.
        let visible = ui.clip_rect();
        let mut area = super::scroll_rail::area(
            egui::ScrollArea::vertical().id_salt("markdown-view"),
            &mut self.rail,
        );
        if pending {
            area = area.vertical_scroll_offset(offset);
        }
        let mut scrolled = 0.0;
        let mut origin_seen: Option<egui::Pos2> = None;
        ui.horizontal_top(|ui| {
            if outline_width > 0.0 {
                self.outline_column(
                    ui,
                    outline_width,
                    &palette,
                    &outline,
                    current.as_deref(),
                    total,
                    view.commands,
                );
            }
            ui.add_space(pad);
            let mut page_ui = Self::page_area(ui, total, pad);
            let scroll = area.auto_shrink([false, false]).show(&mut page_ui, |ui| {
                // A drag that reached the edge asked for this frame to walk the page; the request
                // is taken here, inside the area, because that is the only place it can be spent.
                self.page.follow.walk(ui);
                self.page.follow.remember(ui.clip_rect());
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
                        // The column we chose, not the space left after a scroll bar appeared: a
                        // layout keyed on that changes its mind every other frame, and scrolls not.
                        self.page.fit(column);
                        // A scroll moves the column, not the text: the kept rectangles are moved
                        // with it here, before anything this frame reads them.
                        let _ = self.page.moved_to(origin);
                        // Parsed once per text, not once per frame: a scroll or a blink changes no
                        // byte, and this parse is three milliseconds of the wheel's budget.
                        let blocks = self.blocks.drawn(blocks_of, self.page.literal());
                        // Furniture below the labels: the previous pass has the real rectangles.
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
                            source: blocks_of,
                            width: column,
                            family: view.font.family.clone(),
                            body: size,
                            origin,
                            palette: &palette,
                            directory: directory.as_deref(),
                        };
                        // The selection is laid under the words: a band painted after the runs
                        // hides what it selects. Its rectangles are last frame's.
                        caret::underlay(
                            ui.painter(),
                            self.page.rects(),
                            blocks_of,
                            self.page.selection(view.caret, view.selection),
                            &palette,
                        );
                        // Two passes, one page: a projection when something asked for it, and a
                        // plain repaint of the shapes the last one made while the reader types.
                        let projected = self.page.wants_layout();
                        let laid = match projected {
                            true => {
                                self.code_rows.prune(&blocks);
                                Some(flow_draw::laid(ui, &sheet, &blocks, &mut self.code_rows))
                            }
                            false => {
                                flow_draw::paint(
                                    ui,
                                    self.page.rects(),
                                    &blocks,
                                    &sheet,
                                    &mut self.code_rows,
                                );
                                None
                            }
                        };
                        let bottom = laid
                            .as_deref()
                            .unwrap_or_else(|| self.page.rects())
                            .iter()
                            .map(|drawn| drawn.rect.bottom())
                            .fold(origin.y, f32::max);
                        match laid {
                            Some(laid) => {
                                self.nav.record(&blocks, &laid, origin);
                                // Only a real projection becomes what the page believes it is
                                // showing; a repaint drew the rectangles the page already had.
                                self.page.place(laid, blocks_of);
                            }
                            None => {
                                self.nav.record(&blocks, self.page.rects(), origin);
                                self.page.kept();
                            }
                        }
                        // A caret that walks past the window edge takes the page with it.
                        self.page.follow_caret(ui, blocks_of, view.caret, size);
                        origin_seen = Some(origin);
                        bottom
                    })
                    .inner;
                page_frame::report(ui, start, bottom);
            });
            super::scroll_rail::show(
                &mut page_ui,
                "markdown-view",
                visible,
                scroll.state.clamped_offset().y,
                scroll.content_size.y,
                &mut self.rail,
            );
            scrolled = scroll.state.clamped_offset().y;
        });
        if let Some(origin) = origin_seen {
            // The page's geometry, so a click and the caret speak file bytes.
            let typed = self.page.frame(
                ui,
                blocks_of,
                column,
                view.font.family.clone(),
                origin,
                &palette,
                size,
                view.caret,
                view.selection,
                &self.code_rows,
            );
            // The page asks for the caret to move, never moves one; a language row commits from
            // inside the scrolling area, so it is handed over here.
            view.commands.extend(typed);
            view.commands.extend(self.code_rows.take());
        }
        view.scroll_offset = scrolled;
        self.nav.scrolled(scrolled);
        view.reached_end = true;
        page_frame::slow(phase, self.page.rects().len());
    }

    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }
}
pub use self::configure::MarkdownConfigure;
#[cfg(test)]
#[path = "frame/page_cursor_tests.rs"]
mod cursor_tests;
#[cfg(test)]
#[path = "frame/page_link_tests.rs"]
mod link_tests;
#[cfg(test)]
#[path = "frame/outline_tests.rs"]
mod outline_tests;
#[cfg(test)]
#[path = "frame/page_picture_tests.rs"]
mod picture_tests;
#[cfg(test)]
#[path = "frame/page_rhythm_tests.rs"]
mod rhythm_tests;
