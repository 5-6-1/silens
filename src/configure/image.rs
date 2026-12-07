//! Image renderer: raster images drawn in place, with zoom and scrolling.
//!
//! The decoding is already in the tree — `egui_commonmark`'s image feature pulls in `egui_extras`
//! image loaders, which pull in the `image` crate — so this configuration is a viewer, not a
//! decoder: it hands egui the file's URI and lets the loader do the work.
//!
//! Formats follow what that loader decodes: PNG, JPEG, GIF (first frame), WebP, BMP, ICO, AVIF.

use egui::Ui;

use super::{
    Action, Command, Identity, ParamChange, Parameter, Render, RenderConfigure, View, Zoom,
};
use just_open::types::document::{Document, Source};

/// Suffixes the loader decodes.
///
/// This list and the `image` features in `Cargo.toml` are one fact told twice: a suffix here that
/// the loader cannot decode opens a page with a red triangle instead of a picture. AVIF is in
/// that state on purpose — its decoder needs an encoder-sized dependency tree, so an AVIF file
/// opens as bytes rather than as a broken picture.
const SUFFIXES: &[&str] = &["png", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "tif", "tiff"];

/// A picture is a block too: the size it was last drawn at is kept, so the next frame can put it
/// in the middle of the window instead of against the top-left corner.
#[derive(Default)]
pub struct ImageRender {
    drawn: egui::Vec2,
    drawn_at: f32,
    /// How wide the reader dragged the facts column, remembered per tab.
    compare_width: Option<f32>,
}

impl Render for ImageRender {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        let total = ui.available_width();
        let column = super::compare_column::width(ui.ctx(), self.compare_width, total);
        if column <= 0.0 {
            self.picture(ui, view);
            return;
        }
        let palette = *view.palette;
        let rows = info_rows(view);
        // The picture is measured from the space it is given: inside a horizontal row the
        // available height would be the row's own, which is nothing until something is in it.
        let body = egui::vec2(
            (total - column - super::compare_column::DIVIDER).max(1.0),
            ui.available_height(),
        );
        ui.horizontal_top(|ui| {
            super::compare_column::info(ui, column, &rows, &palette);
            ui.allocate_ui_with_layout(body, egui::Layout::top_down(egui::Align::Min), |ui| {
                self.picture(ui, view)
            });
        });
        super::compare_column::draw_divider(ui, column, total, &palette, &mut self.compare_width);
    }
}

impl ImageRender {
    /// The picture itself: the zoom row, the centred image, wheel to zoom and drag to scroll.
    fn picture(&mut self, ui: &mut Ui, view: &mut View<'_>) {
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
        let zoom = zoom_scale(view.params.get("zoom").copied().unwrap_or(100.0));
        // The size it was drawn at last frame, rescaled to the zoom of this one: a picture is
        // centred by its own size, and measuring it before drawing it would mean decoding twice.
        let size =
            if self.drawn_at > 0.0 { self.drawn * (zoom / self.drawn_at) } else { self.drawn };
        let width_air = ((ui.available_size().x - size.x) * 0.5).max(0.0);

        // A zoom row, because a picture you cannot enlarge is a thumbnail: no shortcut to
        // guess, and the wheel means scrolling everywhere else in the app. It starts where the
        // picture starts, so the two read as one block rather than a caption and a stray row.
        // The SVG shows the same row, so one viewer's habit works in the other.
        super::zoom_row::row(ui, view, zoom * 100.0, width_air);

        let mut area = egui::ScrollArea::both().id_salt("image-view");
        if pending {
            area = area.vertical_scroll_offset(offset);
        }
        if self.drawn == egui::Vec2::ZERO {
            // The first frame cannot know the size yet; ask for the frame that can put it right.
            ui.ctx().request_repaint();
        }
        let scroll = area.auto_shrink([false, false]).show(ui, |ui| {
            // Centre in the viewport the reader can see, not in the row's own idea of its
            // width: the two differ by the scrollbar, and a picture centred in the wider one
            // sits a few points right of where it looks centred.
            let shown = ui.clip_rect();
            let air_y = ((shown.height() - size.y) * 0.5).max(0.0);
            ui.add_space(air_y);
            // `fit_to_original_size` keeps the picture at its own resolution and scales from
            // there, so 100% is one image pixel per point.
            let response = ui
                .horizontal(|ui| {
                    // No gap between the air and the picture: the centring is arithmetic, and a
                    // widget spacing added after it would push the picture off centre.
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(((shown.width() - size.x) * 0.5).max(0.0));
                    ui.add(
                        egui::Image::new(&uri)
                            .fit_to_original_size(zoom)
                            .sense(egui::Sense::drag()),
                    )
                })
                .inner;
            self.drawn = response.rect.size();
            self.drawn_at = zoom;
            if response.hovered() {
                // Ctrl+wheel zooms, single wheel scrolls: the convention on every image viewer.
                let wheel = ui.input(|input| {
                    if input.modifiers.command { input.smooth_scroll_delta.y } else { 0.0 }
                });
                if wheel.abs() > 0.5 {
                    let step = if wheel > 0.0 { Zoom::In } else { Zoom::Out };
                    view.commands.push(Command::Zoom(step));
                }
            }
            if response.dragged() {
                ui.scroll_with_delta(-response.drag_delta());
            }
        });
        view.scroll_offset = scroll.state.clamped_offset().y;
        view.reached_end = true;
    }
}

/// What the facts column says about a picture.
fn info_rows(view: &View<'_>) -> Vec<(&'static str, String)> {
    let Some(path) = direct_path(view) else {
        return vec![("说明", "归档内的图片没有可读的路径".to_owned())];
    };
    let mut rows = Vec::new();
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    rows.push(("文件名", name));
    let format = path.extension().map(|e| e.to_string_lossy().to_uppercase()).unwrap_or_default();
    rows.push(("格式", format));
    if let Some((width, height)) = super::image_size::of_file(&path) {
        rows.push(("尺寸", format!("{width} × {height} 像素")));
    }
    // The size says how much room a picture has; the depth says what is in each pixel.
    if let Some(depth) = super::image_depth::of_file(&path) {
        rows.push(("位深", depth.bits_said()));
        rows.push(("色彩空间", depth.space_said()));
    }
    if let Ok(meta) = std::fs::metadata(&path) {
        rows.push(("大小", readable_size(meta.len())));
    }
    rows.push(("路径", path.display().to_string()));
    rows
}

/// Bytes as a reader would say them: a whole number below a kilobyte, one decimal above.
fn readable_size(bytes: u64) -> String {
    const K: f64 = 1024.0;
    let b = bytes as f64;
    if b < K {
        return format!("{bytes} 字节");
    }
    if b < K * K {
        return format!("{:.1} KB", b / K);
    }
    format!("{:.1} MB", b / (K * K))
}

/// The file behind the picture, when it lives on disk.
fn direct_path(view: &View<'_>) -> Option<std::path::PathBuf> {
    match &view.doc.source() {
        Source::Direct(path) => Some(path.clone()),
        _ => None,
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

/// Zoom percent to a scale factor. The parameter's range is the clamp, so a mapping file
/// cannot ask for a picture ten thousand times its size.
pub(crate) fn zoom_scale(percent: f32) -> f32 {
    (percent / 100.0).clamp(0.1, 4.0)
}

/// One step of the zoom buttons: a quarter in either direction, inside the same range.
pub(crate) fn zoom_step(current: f32, action: Action) -> f32 {
    match action {
        Action::Zoom(Zoom::In) => (current * 1.25).min(400.0),
        Action::Zoom(Zoom::Out) => (current / 1.25).max(10.0),
        Action::Zoom(Zoom::Reset) => 100.0,
    }
}

// One trait implementation per configuration: everything else is the default, so this
// configuration renders and does not edit.
impl crate::configure::Configure for ImageConfigure {
    /// A picture has no text to mirror, so the column says what the file is instead.
    fn companion(&self) -> crate::app::view::companion::Companion {
        crate::app::view::companion::Companion::Info
    }
}
impl RenderConfigure for ImageConfigure {
    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(ImageRender::default()))
    }

    /// A picture is bytes from beginning to end, and the renderer wants exactly that — this is
    /// what keeps a PNG out of the text path that would otherwise paint its header.
    fn renders_binary(&self) -> bool {
        true
    }

    /// There is no text layer to read: the renderer works from the file itself.
    fn loads_text(&self) -> bool {
        false
    }

    fn pixel_size(&self, path: &std::path::Path) -> Option<(u32, u32)> {
        super::image_size::of_file(path)
    }

    fn parameters(&self) -> Vec<Parameter> {
        vec![
            Parameter { key: "zoom", label: "缩放 %", min: 10.0, max: 400.0, default: 100.0 },
            super::typography::compare_parameter(),
        ]
    }

    fn act(&self, action: Action, values: &super::ParameterValues) -> Option<ParamChange> {
        // The default maps zoom onto `size`; a picture has no text size.
        let current = values.get("zoom").copied().unwrap_or(100.0);
        let value = zoom_step(current, action);
        (value != current).then_some(ParamChange { key: "zoom", value })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_is_a_scale_inside_the_parameters_own_range() {
        assert!((zoom_scale(100.0) - 1.0).abs() < 1e-6);
        assert!((zoom_scale(25.0) - 0.25).abs() < 1e-6);
        assert!((zoom_scale(1_000.0) - 4.0).abs() < 1e-6, "clamped at 400%");
        assert!((zoom_scale(0.0) - 0.1).abs() < 1e-6, "clamped at 10%");
    }

    #[test]
    fn a_zoom_button_steps_by_a_quarter_and_stops_at_the_ends() {
        assert!((zoom_step(100.0, Action::Zoom(Zoom::In)) - 125.0).abs() < 1e-4);
        assert!((zoom_step(100.0, Action::Zoom(Zoom::Out)) - 80.0).abs() < 1e-4);
        assert!((zoom_step(400.0, Action::Zoom(Zoom::In)) - 400.0).abs() < 1e-4);
        assert!((zoom_step(10.0, Action::Zoom(Zoom::Out)) - 10.0).abs() < 1e-4);
        assert!((zoom_step(37.0, Action::Zoom(Zoom::Reset)) - 100.0).abs() < 1e-4);
    }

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

    #[test]
    fn a_size_is_said_the_way_a_reader_says_it() {
        assert_eq!(readable_size(0), "0 字节");
        assert_eq!(readable_size(1023), "1023 字节");
        assert_eq!(readable_size(1024), "1.0 KB");
        assert_eq!(readable_size(1536), "1.5 KB");
        assert_eq!(readable_size(3 * 1024 * 1024), "3.0 MB");
    }
}
