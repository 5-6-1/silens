//! A picture keeps its whole Markdown construct as the editable source range.
//!
//! A paragraph that is nothing but an image is drawn as one picture of its own; an image inside a
//! line of prose is drawn where the line reaches it, so the words on either side keep their places.

use std::ops::Range;
use std::path::Path;

use super::flow::{Drawn, Sheet};
use super::map;

/// Draw a paragraph that contains only an image. Mixed prose keeps the ordinary inline flow.
pub(crate) fn draw(
    ui: &mut egui::Ui, sheet: &Sheet, block: &map::Block, index: usize, origin: egui::Pos2,
) -> Option<(Drawn, f32)> {
    let (source, width, directory) = (sheet.source, sheet.width, sheet.directory);
    let (span, url) = picture(block)?;
    let uri = uri(&url, directory)?;
    let area = egui::Rect::from_min_size(origin, egui::vec2(width.max(40.0), f32::INFINITY));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
    let response = child.add(image(uri, width));
    let run = map::Run {
        text: source.get(span.clone())?.to_owned(),
        source: span.clone(),
        style: map::Style::Plain,
        url: Some(url),
        picture: Some(span),
    };
    let bottom = response.rect.bottom();
    Some((Drawn { run, rect: response.rect, block: index, galley: None, cell: None }, bottom))
}

/// A picture met inside a line of prose, drawn at its own size in the room the line has left.
pub(crate) fn inline(
    ui: &mut egui::Ui, run: &map::Run, sheet: &Sheet, room: f32,
) -> Option<egui::Rect> {
    let uri = picture_uri(run, sheet)?;
    Some(ui.add(image(uri, room.max(40.0))).rect)
}

/// Whether any picture on the laid page is still waiting for its texture, so the page has to be
/// laid out again once it arrives. The first projection places a picture at its loading size; a
/// later repaint would keep that rectangle, so the page has to stay open to a new projection.
pub(crate) fn waiting(ui: &egui::Ui, drawn: &[Drawn], sheet: &Sheet) -> bool {
    drawn
        .iter()
        .filter(|run| run.run.picture.is_some())
        .filter_map(|run| picture_uri(&run.run, sheet))
        .any(|uri| match image(uri, sheet.width).load_for_size(ui.ctx(), ui.available_size()) {
            Ok(poll) => poll.is_pending(),
            Err(_) => false,
        })
}

/// Where a picture run points, when the file it names is there to be read.
pub(crate) fn picture_uri(run: &map::Run, sheet: &Sheet) -> Option<String> {
    run.picture.as_ref()?;
    uri(run.url.as_deref()?, sheet.directory)
}

/// Put a picture back where the last projection put it, without asking for its size again.
///
/// The page keeps its shape while the reader types; a picture is a widget, so keeping the shape
/// means adding the same widget at the same rectangle.
pub(crate) fn cached(ui: &mut egui::Ui, run: &super::flow::Drawn, sheet: &Sheet) {
    let Some(uri) = picture_uri(&run.run, sheet) else {
        return;
    };
    let rect = run.rect;
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    child.add_sized(rect.size(), image(uri, rect.width()));
}

/// The image widget both ways of drawing a picture use: its own size, never larger than the room.
fn image(uri: String, width: f32) -> egui::Image<'static> {
    egui::Image::new(uri)
        .fit_to_original_size(1.0)
        .max_width(width)
        .corner_radius(crate::theme::radius_sm())
        .sense(egui::Sense::click())
}

/// One image construct, only when no surrounding prose would be hidden by drawing it.
fn picture(block: &map::Block) -> Option<(Range<usize>, String)> {
    let first = block.runs.first()?;
    let span = first.picture.clone()?;
    let url = first.url.clone()?;
    block.runs.iter().all(|run| run.picture.as_ref() == Some(&span)).then_some((span, url))
}

/// Remote loaders accept their own URIs; a relative file belongs to the document's folder.
fn uri(url: &str, directory: Option<&Path>) -> Option<String> {
    if url.contains("://") || url.starts_with("data:") {
        return Some(url.to_owned());
    }
    let path = Path::new(url);
    let path = if path.is_absolute() { path.to_path_buf() } else { directory?.join(path) };
    path.is_file().then(|| format!("file:///{}", path.display().to_string().replace('\\', "/")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_whole_picture_paragraph_becomes_an_image() {
        let whole = map::blocks("![alt](pic.png)\n");
        let (span, url) = picture(&whole[0]).expect("a whole picture");
        assert_eq!(url, "pic.png");
        assert_eq!(span, 0..15);
        let mixed = map::blocks("see ![alt](pic.png) here\n");
        assert!(picture(&mixed[0]).is_none(), "surrounding prose stays visible");
    }

    #[test]
    fn a_relative_picture_uses_the_documents_folder() {
        let folder = std::env::temp_dir().join(format!("silens-picture-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a temporary folder");
        std::fs::write(folder.join("pic.png"), b"not decoded by this test")
            .expect("a picture file");
        let uri = uri("pic.png", Some(&folder)).expect("a file URI");
        assert!(uri.starts_with("file:///"));
        assert!(uri.ends_with("/pic.png"));
        std::fs::remove_dir_all(folder).expect("remove the temporary folder");
    }

    fn sheet<'a>(source: &'a str, directory: Option<&'a Path>) -> Sheet<'a> {
        Sheet {
            source,
            width: 600.0,
            family: egui::FontFamily::Proportional,
            body: 13.0,
            origin: egui::pos2(10.0, 5.0),
            palette: crate::theme::active(),
            directory,
        }
    }

    #[test]
    fn a_picture_inside_a_line_points_at_its_own_file() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let source = "see ![alt](picture.png) here\n";
        let sheet = sheet(source, Some(&folder));
        let blocks = map::blocks(source);
        let run = blocks[0].runs.iter().find(|run| run.picture.is_some()).expect("the image run");
        let uri = picture_uri(run, &sheet).expect("a file URI for the picture");
        assert!(uri.ends_with("/picture.png"), "{uri}");
    }

    #[test]
    fn a_picture_whose_file_is_missing_is_not_drawn() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let source = "see ![alt](gone.png) here\n";
        let sheet = sheet(source, Some(&folder));
        let blocks = map::blocks(source);
        let run = blocks[0].runs.iter().find(|run| run.picture.is_some()).expect("the image run");
        assert!(picture_uri(run, &sheet).is_none(), "no file, nothing to draw");
    }

    #[test]
    fn a_run_of_prose_is_not_a_picture() {
        let source = "just words\n";
        let sheet = sheet(source, None);
        let blocks = map::blocks(source);
        assert!(picture_uri(&blocks[0].runs[0], &sheet).is_none());
    }
}
