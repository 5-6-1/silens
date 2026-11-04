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

use super::{Artifact, Identity, Parameter, Render, RenderConfigure, View};
use just_open::types::document::{Document, Source};

pub struct SvgRender;

impl Render for SvgRender {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        let offset = view.scroll_offset;
        let pending = view.scroll_pending;
        let zoom = (view.params.get("zoom").copied().unwrap_or(100.0) / 100.0).clamp(0.25, 4.0);
        let pixels_per_point = ui.ctx().pixels_per_point();
        let target_width = (view.width * zoom).max(32.0);
        let source = match view.doc.source() {
            Source::Direct(path) => Some(path.clone()),
            _ => None,
        };

        let mut area = egui::ScrollArea::both().id_salt("svg-view");
        if pending {
            area = area.vertical_scroll_offset(offset);
        }
        let scroll = area.auto_shrink([false, false]).show(ui, |ui| {
            let Some(path) = source.as_ref() else {
                ui.label(
                    RichText::new("归档内的 SVG 暂不支持渲染").size(13.0).color(view.palette.text2),
                );
                return;
            };

            let modified = std::fs::metadata(path).and_then(|meta| meta.modified()).ok();
            let key = format!(
                "svg:{}:{:?}:{}:{}",
                path.display(),
                modified,
                target_width.round() as i32,
                (pixels_per_point * 100.0).round() as i32
            );

            let cached = view.cache.entry(&key).and_then(|artifact| artifact.texture.clone());
            if let Some(texture) = cached {
                let size = texture.size_vec2() / pixels_per_point;
                ui.image((texture.id(), size));
                return;
            }

            match rasterize(path, target_width, pixels_per_point) {
                Ok((image, width, height)) => {
                    let handle = ui.ctx().load_texture(&key, image, egui::TextureOptions::LINEAR);
                    let bytes =
                        (width * height * pixels_per_point * pixels_per_point * 4.0) as usize;
                    view.cache
                        .put(key, Artifact { texture: Some(handle.clone()), text: None, bytes });
                    ui.image((handle.id(), egui::vec2(width, height)));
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

        view.scroll_offset = scroll.state.clamped_offset().y;
        view.reached_end = true;
    }

    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }
}

/// Rasterise to premultiplied RGBA for egui, at `width` points.
fn rasterize(
    path: &std::path::Path, width: f32, pixels_per_point: f32,
) -> Result<(egui::ColorImage, f32, f32), String> {
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;

    let mut options = resvg::usvg::Options::default();
    options.fontdb_mut().load_system_fonts();
    let tree = resvg::usvg::Tree::from_data(&bytes, &options).map_err(|error| error.to_string())?;

    let size = tree.size();
    let scale = (width * pixels_per_point) / size.width().max(1.0);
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
    Ok((image, pixel_width as f32 / pixels_per_point, pixel_height as f32 / pixels_per_point))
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

impl RenderConfigure for SvgConfigure {
    fn editable(&self) -> bool {
        false
    }

    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(SvgRender))
    }

    fn opens_rendered(&self) -> bool {
        true
    }

    fn parameters(&self) -> Vec<Parameter> {
        vec![Parameter { key: "zoom", label: "缩放 %", min: 25.0, max: 400.0, default: 100.0 }]
    }
}
