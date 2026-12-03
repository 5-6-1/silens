//! Image renderer: raster images drawn in place, with zoom and scrolling.
//!
//! The decoding is already in the tree — `egui_commonmark`'s image feature pulls in `egui_extras`
//! image loaders, which pull in the `image` crate — so this configuration is a viewer, not a
//! decoder: it hands egui the file's URI and lets the loader do the work.
//!
//! Formats follow what that loader decodes: PNG, JPEG, GIF (first frame), WebP, BMP, ICO, AVIF.

use egui::{RichText, Ui};

use super::{
    Action, Command, Identity, ParamChange, Parameter, Render, RenderConfigure, View, Zoom,
};
use just_open::types::document::{Document, Source};

/// Suffixes the loader decodes.
const SUFFIXES: &[&str] =
    &["png", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "avif", "tif", "tiff"];

/// A picture is a block too: the size it was last drawn at is kept, so the next frame can put it
/// in the middle of the window instead of against the top-left corner.
#[derive(Default)]
pub struct ImageRender {
    drawn: egui::Vec2,
    drawn_at: f32,
}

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
        let zoom = zoom_scale(view.params.get("zoom").copied().unwrap_or(100.0));
        // The size it was drawn at last frame, rescaled to the zoom of this one: a picture is
        // centred by its own size, and measuring it before drawing it would mean decoding twice.
        let size =
            if self.drawn_at > 0.0 { self.drawn * (zoom / self.drawn_at) } else { self.drawn };
        let width_air = ((ui.available_size().x - size.x) * 0.5).max(0.0);

        // A zoom row, because a picture you cannot enlarge is a thumbnail: no shortcut to
        // guess, and the wheel means scrolling everywhere else in the app. It starts where the
        // picture starts, so the two read as one block rather than a caption and a stray row.
        ui.horizontal(|ui| {
            ui.add_space(width_air);
            ui.label(
                RichText::new(format!("{:.0}%", zoom * 100.0)).size(12.0).color(view.palette.text2),
            );
            for (label, step) in [("−", Zoom::Out), ("+", Zoom::In), ("1:1", Zoom::Reset)] {
                if ui.small_button(label).clicked() {
                    view.commands.push(Command::Zoom(step));
                }
            }
        });

        let mut area = egui::ScrollArea::both().id_salt("image-view");
        if pending {
            area = area.vertical_scroll_offset(offset);
        }
        let space = ui.available_size();
        let air = egui::vec2(width_air, ((space.y - size.y) * 0.5).max(0.0));
        if self.drawn == egui::Vec2::ZERO {
            // The first frame cannot know the size yet; ask for the frame that can put it right.
            ui.ctx().request_repaint();
        }
        let scroll = area.auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(air.y);
            // `fit_to_original_size` keeps the picture at its own resolution and scales from
            // there, so 100% is one image pixel per point.
            let response = ui
                .horizontal(|ui| {
                    ui.add_space(air.x);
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
impl crate::configure::Configure for ImageConfigure {}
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

    fn parameters(&self) -> Vec<Parameter> {
        vec![Parameter { key: "zoom", label: "缩放 %", min: 10.0, max: 400.0, default: 100.0 }]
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
}
