//! Image renderer: raster images drawn in place, with zoom and scrolling.
//!
//! The decoding is already in the tree — `egui_commonmark`'s image feature pulls in `egui_extras`
//! image loaders, which pull in the `image` crate — so this configuration is a viewer, not a
//! decoder: it hands egui the file's URI and lets the loader do the work.
//!
//! Formats follow what that loader decodes; the list itself lives in `types::picture`, with the
//! reason each absence is absent.

use egui::Ui;

use super::{
    Action, Command, Identity, ParamChange, Parameter, Render, RenderConfigure, View, Zoom,
};
use crate::i18n;
use silens::types::document::{Document, Source};

/// A picture is a block too: the size it was last drawn at is kept, so the next frame can put it
/// in the middle of the window instead of against the top-left corner.
#[derive(Default)]
pub struct ImageRender {
    drawn: egui::Vec2,
    drawn_at: f32,
    /// The `bytes://` URI for a suffix `egui_extras` refuses by name, made once per picture.
    bytes: Option<String>,
    /// The offset a drag on this view's rail asked for.
    rail: super::scroll_rail::Pending,
}

impl Render for ImageRender {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        self.picture(ui, view);
    }
}

impl ImageRender {
    /// The URI egui should load for this picture.
    ///
    /// `egui_extras` decides support from the suffix, through `image::ImageFormat::from_extension`
    /// — whose table has `jpg`, `jpeg` and `jfif`, and not `jpe`, although every image tool calls
    /// `.jpe` a JPEG. Such a suffix is handed over as a `bytes://<name>.jpg` URI with the file's
    /// bytes included once, so the same JPEG decoder runs and the reader sees the picture instead
    /// of a refusal triangle.
    fn loader_uri(&mut self, ctx: &egui::Context, view: &View<'_>, file_uri: String) -> String {
        if !needs_bytes(&file_uri) {
            return file_uri;
        }
        let Some(uri) = self.bytes.clone() else {
            let Source::Direct(path) = &view.doc.source() else {
                return file_uri;
            };
            let Ok(bytes) = std::fs::read(path) else {
                return file_uri;
            };
            let stem = path.file_stem().map_or_else(String::new, |s| s.to_string_lossy().into());
            let uri = format!("bytes://{stem}.jpg");
            ctx.include_bytes(uri.clone(), bytes);
            self.bytes = Some(uri.clone());
            return uri;
        };
        uri
    }

    /// The picture itself: the zoom row, the centred image, wheel to zoom and drag to scroll.
    fn picture(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        let offset = view.scroll_offset;
        let pending = view.scroll_pending;
        let Some(file_uri) = document_uri(view) else {
            // An image inside a container is not unpacked, so say so rather than showing nothing.
            ui.label(
                egui::RichText::new(i18n::t("image-in-archive"))
                    .size(13.0)
                    .color(view.palette.text2),
            );
            return;
        };
        let uri = self.loader_uri(ui.ctx(), view, file_uri);
        let zoom = zoom_scale(view.params.number("zoom").unwrap_or(100.0));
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

        let mut area = super::scroll_rail::area(
            egui::ScrollArea::both().id_salt("image-view"),
            &mut self.rail,
        );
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
                let wheel = {
                    let facts = crate::configure::input_facts::InputFacts::capture(ui.ctx());
                    if facts.modifiers().command { facts.scroll_delta().y } else { 0.0 }
                };
                if wheel.abs() > 0.5 {
                    let step = if wheel > 0.0 { Zoom::In } else { Zoom::Out };
                    view.commands.push(Command::Zoom(step));
                }
            }
            if response.dragged() {
                ui.scroll_with_delta(-response.drag_delta());
            }
        });
        super::scroll_rail::show(
            ui,
            ui.clip_rect(),
            scroll.state.clamped_offset().y,
            scroll.content_size.y,
            &mut self.rail,
        );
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

/// Whether `egui_extras` will refuse this URI by its suffix alone.
///
/// It asks `image::ImageFormat::from_extension`, so the answer is exactly that table's answer:
/// `.png`/`.jpg`/`.gif` are known, `.jpe` is not.
fn needs_bytes(uri: &str) -> bool {
    let path = uri.split('#').next().unwrap_or(uri);
    let Some(extension) = std::path::Path::new(path).extension() else {
        return false;
    };
    image::ImageFormat::from_extension(extension).is_none()
}

/// Claims the raster image suffixes.
#[derive(Clone, Copy, Debug, Default)]
pub struct ImageConfigure;

impl Identity for ImageConfigure {
    fn name(&self) -> &'static str {
        "图片"
    }

    fn suit(&self) -> &'static [&'static str] {
        silens::types::picture::SUFFIXES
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

    fn pixel_size(&self, path: &std::path::Path) -> Option<(u32, u32)> {
        super::image_size::of_file(path)
    }

    fn parameters(&self) -> Vec<Parameter> {
        vec![Parameter::range("zoom", "zoom-label", 10.0, 400.0, 100.0)]
    }

    fn act(&self, action: Action, values: &super::ParameterValues) -> Option<ParamChange> {
        // The default maps zoom onto `size`; a picture has no text size.
        let current = values.number("zoom").unwrap_or(100.0);
        let value = zoom_step(current, action);
        (value != current).then_some(ParamChange { key: "zoom", value: value.into() })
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
    fn every_suffix_in_the_shared_list_is_admitted_and_binary() {
        use silens::types::{kind::Kind, picture};
        assert_eq!(ImageConfigure.suit(), picture::SUFFIXES, "one list, not two");
        for suffix in picture::SUFFIXES {
            assert!(ImageConfigure.admits(Some(suffix)), "{suffix} is listed, so it is admitted");
            assert_eq!(
                Kind::from(*suffix),
                Kind::Binary,
                "{suffix} is presented as a picture, so `kind` must not call it text"
            );
        }
        assert!(!ImageConfigure.admits(Some("txt")));
    }

    /// The suffix the two lists disagreed on: `.jpe` is a JPEG, and it opened as raw bytes.
    #[test]
    fn a_jpe_file_opens_as_a_picture() {
        assert!(ImageConfigure.admits(Some("jpe")));
    }

    /// `egui_extras` accepts a suffix or refuses it by `image`'s table alone.
    #[test]
    fn a_suffix_image_does_not_know_is_handed_over_as_bytes() {
        assert!(needs_bytes("file:///p/pic.jpe"), "`.jpe` is not in image's table");
        assert!(!needs_bytes("file:///p/pic.jpg"));
        assert!(!needs_bytes("file:///p/pic.jpeg"));
        assert!(!needs_bytes("file:///p/pic.png"));
        assert!(!needs_bytes("file:///p/pic.gif"));
    }

    #[test]
    fn the_image_configuration_is_a_render_configuration() {
        use super::super::Aspect;
        assert_eq!(ImageConfigure.aspect(), Aspect::Render);
        assert!(ImageConfigure.render(&Document::untitled()).is_some());
    }
}
