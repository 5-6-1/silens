//! SVG renderer: rasterises the file with `resvg` and shows the result as a
//! texture.
//!
//! This is the reference case for a heavy configuration: `resvg`/`usvg`/
//! `tiny-skia` and the system font database are touched only when an SVG is
//! actually rendered, the raster lives in the shared byte-budgeted [`Cache`]
//! keyed by path + mtime + target width + zoom, and the document is read straight
//! from the path instead of going through the decoded-text buffer.
//!
//! [`Cache`]: crate::configure::Cache

use egui::{RichText, Ui};

use super::{Action, Artifact, Identity, ParamChange, Parameter, Render, RenderConfigure, View};
use just_open::types::document::{Document, Source};

mod follow;
mod scan;

pub struct SvgRender {
    /// The picture's own width in points, measured from its first raster, so that `100%` can mean
    /// what it means for every other picture: one pixel of the file to one point on the screen.
    /// Without it the raster was always as wide as the panel, and `原始大小` could not be truthful.
    natural: Option<(std::path::PathBuf, egui::Vec2)>,
    /// A width the reader dragged the source column to, in points.
    compare_width: Option<f32>,
    /// The bytes and boxes of every named element, read again whenever the raster changes.
    anchors: follow::Anchors,
    /// Where the column was last told to go, so a reader who moved it is not pulled back.
    following: follow::Following,
}

/// The width the rasteriser is asked for: the viewport at the requested zoom, with a floor so
/// a collapsed panel does not rasterise a zero-width image.
pub(crate) fn target_width(view_width: f32, zoom: f32) -> f32 {
    (view_width * zoom).max(32.0)
}

impl Render for SvgRender {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        let offset = view.scroll_offset;
        let pending = view.scroll_pending;
        let zoom = (view.params.get("zoom").copied().unwrap_or(100.0) / 100.0).clamp(0.10, 4.0);
        let pixels_per_point = ui.ctx().pixels_per_point();
        let source = match view.doc.source() {
            Source::Direct(path) => Some(path.clone()),
            _ => None,
        };
        let natural = self
            .natural
            .as_ref()
            .filter(|(path, _)| Some(path) == source.as_ref())
            .map(|(_, size)| *size);
        // The file's own size times the zoom; the panel's width only stands in for the one frame
        // before the first raster has said how big the file is.
        let target_width = match natural {
            Some(size) => (size.x * zoom).max(32.0),
            None => target_width(view.width, zoom),
        };
        // A picture is centred by its own size, the same way an image is: a 320×200 diagram in a
        // 900 point window belongs in the middle, not against the top-left corner.
        let size = natural.map(|size| size * zoom);
        let width_air = size.map_or(0.0, |size| ((ui.available_size().x - size.x) * 0.5).max(0.0));
        if natural.is_none() {
            // The first frame has no size yet; ask for the frame that can centre it.
            ui.ctx().request_repaint();
        }
        let mut measured = None;
        // The same row the raster image has: "a picture you can enlarge" should not depend on
        // which kind of picture it is. An SVG used to be zoomable only through the typography
        // sheet, which is not where a reader looks when they want to see a diagram larger.
        super::zoom_row::row(ui, view, zoom * 100.0, width_air);

        // The source column, when the reader asked for it, takes the left of the row; the zoom
        // row above it stays the full width, because it belongs to the picture.
        let rows_width = ui.available_width();
        let source_width =
            crate::configure::compare_column::width(ui.ctx(), self.compare_width, rows_width);
        let rows_width = (rows_width - source_width).max(1.0);
        let palette = *view.palette;
        let mut scrolled = 0.0;
        // Where the picture was drawn this frame, and the top edge it was looked at through. The
        // column is drawn before the picture, so both are read by the next frame's column.
        let mut picture: Option<egui::Rect> = None;
        let mut top = ui.clip_rect().top();
        ui.horizontal_top(|ui| {
            if source_width > 0.0 {
                let editable = view.editable;
                let _ = crate::configure::compare_column::column(
                    ui,
                    view,
                    source_width,
                    &self.following.band,
                    editable,
                );
            }
            let space = ui.available_size();
            let air = size.map_or(egui::Vec2::ZERO, |size| {
                egui::vec2(((space.x - size.x) * 0.5).max(0.0), ((space.y - size.y) * 0.5).max(0.0))
            });
            let place = |ui: &mut Ui, image: (egui::TextureId, egui::Vec2)| -> egui::Rect {
                ui.add_space(air.y);
                ui.horizontal(|ui| {
                    ui.add_space(air.x);
                    pan_image(ui, image)
                })
                .inner
                .rect
            };
            let mut area = egui::ScrollArea::both().id_salt("svg-view");
            if pending {
                area = area.vertical_scroll_offset(offset);
            }
            let scroll = area.auto_shrink([false, false]).show(ui, |ui| {
                let Some(path) = source.as_ref() else {
                    ui.label(
                        RichText::new("归档内的 SVG 暂不支持渲染")
                            .size(13.0)
                            .color(view.palette.text2),
                    );
                    return;
                };

                let modified = std::fs::metadata(path).and_then(|meta| meta.modified()).ok();
                let key = cache_key(path, modified, target_width, pixels_per_point);

                let cached = view.cache.entry(&key).and_then(|artifact| artifact.texture.clone());
                if let Some(texture) = cached {
                    let size = texture.size_vec2() / pixels_per_point;
                    picture = Some(place(ui, (texture.id(), size)));
                    top = ui.clip_rect().top();
                    return;
                }

                // Both sides of the texture have to fit in what the painter accepts, and the
                // margin keeps a border of the picture off the very edge of the limit.
                let max_side = ui.ctx().input(|input| input.max_texture_side).max(256) as f32;
                match rasterize(path, target_width, pixels_per_point, max_side * 0.9) {
                    Ok((image, drawn, own)) => {
                        // The file's own size, not the raster's: the first raster is panel-wide, and
                        // storing that would make 100% mean "as wide as the window" forever.
                        measured = Some(own);
                        let handle =
                            ui.ctx().load_texture(&key, image, egui::TextureOptions::LINEAR);
                        let bytes = (drawn.x * drawn.y * pixels_per_point * pixels_per_point * 4.0)
                            as usize;
                        view.cache.put(key, Artifact { texture: Some(handle.clone()), bytes });
                        picture = Some(place(ui, (handle.id(), drawn)));
                        top = ui.clip_rect().top();
                    }
                    Err(error) => {
                        ui.label(
                            RichText::new(format!("SVG 渲染失败：{error}"))
                                .size(13.0)
                                .color(view.palette.error),
                        );
                    }
                }
            });
            scrolled = scroll.state.clamped_offset().y;
        });
        if source_width > 0.0 {
            crate::configure::compare_column::draw_divider(
                ui,
                source_width,
                rows_width,
                &palette,
                &mut self.compare_width,
            );
        }

        if let (Some(size), Some(path)) = (measured, source.clone()) {
            self.natural = Some((path, size));
        }
        // The element whose bytes are being read: the one nearest the top edge of the viewport.
        // The column was drawn above, so moving it is the next frame's work, the same one-frame
        // arrangement the table and the JSON tree have.
        let row_height = crate::app::view::text_util::row_height(12.0);
        if let (Some(drawn), Some((_, natural))) = (picture, self.natural.as_ref())
            && let Some(path) = source.as_ref()
        {
            // The boxes are in the file's own units, so only the file decides them: a zoom or a
            // DPI change repaints the raster but leaves every box the same.
            let key = path.display().to_string();
            self.anchors.refresh(&key, path);
            let placed = view.side.as_deref().map_or(0.0, |side| side.offset);
            let at = self.following.update(&self.anchors, drawn, *natural, top, row_height, placed);
            if let Some(line) = at
                && let Some(side) = view.side.as_deref_mut()
                && (side.offset - line).abs() > 0.5
            {
                side.offset = line;
            }
        }
        view.scroll_offset = scrolled;
        view.reached_end = true;
    }

    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }
}

/// Show the picture and let a drag move it.
///
/// A rasterised SVG is often larger than the window; dragging is what every other image
/// viewer does, and reaching for a scrollbar to pan a diagram is worse.
fn pan_image(ui: &mut Ui, image: (egui::TextureId, egui::Vec2)) -> egui::Response {
    let response = ui.add(egui::Image::new(image).sense(egui::Sense::drag()));
    if response.dragged() {
        // Scroll the view opposite to the pointer, so the picture follows the hand.
        ui.scroll_with_delta(-response.drag_delta());
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    response
}

/// The raster cache key: the file, its version, the target width and the DPI.
///
/// Zoom enters through the target width, so a 200% raster is never mistaken for a 100%
/// one — which would show a blurry picture at double size.
fn cache_key(
    path: &std::path::Path, modified: Option<std::time::SystemTime>, width: f32,
    pixels_per_point: f32,
) -> String {
    format!(
        "svg:{}:{:?}:{}:{}",
        path.display(),
        modified,
        width.round() as i32,
        (pixels_per_point * 100.0).round() as i32
    )
}

/// Rasterise to premultiplied RGBA for egui, at `width` points.
///
/// A tall drawing at a panel-wide width would want more pixels down its side than the painter
/// accepts, so the raster is shrunk until both sides fit: a file that is taller than it is wide
/// shows smaller than the width asked for rather than crashing the window.
fn rasterize(
    path: &std::path::Path, width: f32, pixels_per_point: f32, max_side: f32,
) -> Result<(egui::ColorImage, egui::Vec2, egui::Vec2), String> {
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;

    let mut options = resvg::usvg::Options::default();
    options.fontdb_mut().load_system_fonts();
    let tree = resvg::usvg::Tree::from_data(&bytes, &options).map_err(|error| error.to_string())?;

    let size = tree.size();
    let asked = (width * pixels_per_point) / size.width().max(1.0);
    let tallest = max_side.max(1.0) / size.height().max(1.0);
    let widest = max_side.max(1.0) / size.width().max(1.0);
    let scale = asked.min(tallest).min(widest);
    let pixel_width = (size.width() * scale).round().max(1.0) as u32;
    let pixel_height = (size.height() * scale).round().max(1.0) as u32;

    let mut pixmap = resvg::tiny_skia::Pixmap::new(pixel_width, pixel_height)
        .ok_or_else(|| "cannot allocate pixmap".to_owned())?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );

    let image = egui::ColorImage::from_rgba_premultiplied(
        [pixel_width as usize, pixel_height as usize],
        pixmap.data(),
    );
    let drawn =
        egui::vec2(pixel_width as f32 / pixels_per_point, pixel_height as f32 / pixels_per_point);
    Ok((image, drawn, egui::vec2(size.width(), size.height())))
}

/// Claims the SVG suffix.
#[derive(Clone, Copy, Debug, Default)]
pub struct SvgConfigure;

impl Identity for SvgConfigure {
    fn name(&self) -> &'static str {
        "SVG"
    }

    fn suit(&self) -> &'static [&'static str] {
        &["svg"]
    }
}

// One trait implementation per configuration: everything else is the default, so this
// configuration renders and does not edit.
impl crate::configure::Configure for SvgConfigure {
    /// The picture is the bytes drawn; the bytes are what gets edited.
    fn companion(&self) -> crate::app::view::companion::Companion {
        crate::app::view::companion::Companion::Source
    }
}
impl RenderConfigure for SvgConfigure {
    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(SvgRender {
            natural: None,
            compare_width: None,
            anchors: follow::Anchors::empty(),
            following: follow::Following::default(),
        }))
    }

    fn opens_rendered(&self) -> bool {
        true
    }

    fn parameters(&self) -> Vec<Parameter> {
        vec![
            Parameter { key: "zoom", label: "缩放 %", min: 10.0, max: 400.0, default: 100.0 },
            super::typography::compare_parameter(),
        ]
    }

    fn act(&self, action: Action, values: &super::ParameterValues) -> Option<ParamChange> {
        // A zoom percentage, not a font size: the default would step `size`, which this
        // configuration does not read.
        let current = values.get("zoom").copied().unwrap_or(100.0);
        let value = super::image::zoom_step(current, action);
        (value != current).then_some(ParamChange { key: "zoom", value })
    }
}

#[cfg(test)]
#[path = "svg_tests.rs"]
mod tests;
