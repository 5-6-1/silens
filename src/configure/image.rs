//! Image renderer: raster images drawn in place, with zoom and scrolling.
//!
//! The decoding is already in the tree — `egui_commonmark`'s image feature pulls in `egui_extras`
//! image loaders, which pull in the `image` crate — so this configuration is a viewer, not a
//! decoder: it hands egui the file's URI and lets the loader do the work.
//!
//! Formats follow what that loader decodes: PNG, JPEG, GIF (first frame), WebP, BMP, ICO, AVIF.

use egui::Ui;

use super::{Identity, Parameter, Render, RenderConfigure, View};
use just_open::types::document::{Document, Source};

/// Suffixes the loader decodes.
const SUFFIXES: &[&str] =
    &["png", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "avif", "tif", "tiff"];

pub struct ImageRender;

impl Render for ImageRender {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        let offset = view.scroll_offset;
        let pending = view.scroll_pending;
        let Some(uri) = document_uri(view) else {
            // An image inside a container is not unpacked, so say so rather than showing nothing.
            ui.label(
                egui::RichText::new("归档内的图片暂不支持显示")
                    .size(13.0)
                    .color(view.palette.text2),
            );
            return;
        };
        let zoom = view.params.get("zoom").copied().unwrap_or(100.0).max(10.0) / 100.0;

        let mut area = egui::ScrollArea::both().id_salt("image-view");
        if pending {
            area = area.vertical_scroll_offset(offset);
        }
        let scroll = area.auto_shrink([false, false]).show(ui, |ui| {
            // `fit_to_original_size` keeps the picture at its own resolution and scales from
            // there, so 100% is one image pixel per point.
            ui.add(egui::Image::new(&uri).fit_to_original_size(zoom));
        });
        view.scroll_offset = scroll.state.clamped_offset().y;
        view.reached_end = true;
    }
}

/// The `file://` URI of the document, when it lives on disk.
fn document_uri(view: &View<'_>) -> Option<String> {
    let Source::Direct(path) = &view.doc.source() else {
        return None;
    };
    Some(format!("file:///{}", path.display().to_string().replace('\\', "/")))
}

/// Claims the raster image suffixes.
#[derive(Clone, Copy, Debug, Default)]
pub struct ImageConfigure;

impl Identity for ImageConfigure {
    fn name(&self) -> &'static str {
        "图片"
    }

    fn suit(&self) -> &'static [&'static str] {
        SUFFIXES
    }
}

impl RenderConfigure for ImageConfigure {
    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(ImageRender))
    }

    fn parameters(&self) -> Vec<Parameter> {
        vec![Parameter { key: "zoom", label: "缩放 %", min: 10.0, max: 400.0, default: 100.0 }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_common_raster_formats_are_claimed() {
        for suffix in ["png", "jpg", "gif", "webp"] {
            assert!(ImageConfigure.admits(Some(suffix)), "{suffix} should be admitted");
        }
        assert!(!ImageConfigure.admits(Some("txt")));
    }

    #[test]
    fn the_image_configuration_is_a_render_configuration() {
        use super::super::Aspect;
        assert_eq!(ImageConfigure.aspect(), Aspect::Render);
        assert!(ImageConfigure.render(&Document::untitled()).is_some());
    }
}
