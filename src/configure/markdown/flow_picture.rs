//! A block-level picture keeps its whole Markdown construct as the editable source range.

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
    let response = child.add(
        egui::Image::new(uri)
            .fit_to_original_size(1.0)
            .max_width(width)
            .corner_radius(crate::theme::radius_sm())
            .sense(egui::Sense::click()),
    );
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
        let folder = std::env::temp_dir().join(format!("just-open-picture-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a temporary folder");
        std::fs::write(folder.join("pic.png"), b"not decoded by this test")
            .expect("a picture file");
        let uri = uri("pic.png", Some(&folder)).expect("a file URI");
        assert!(uri.starts_with("file:///"));
        assert!(uri.ends_with("/pic.png"));
        std::fs::remove_dir_all(folder).expect("remove the temporary folder");
    }
}
