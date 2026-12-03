//! A link's own ink.
//!
//! A markdown link used to look exactly like the sentence around it: no colour, no rule, and the
//! destination nowhere in sight, so a reader had no way to tell a link from a word. The page now
//! sets those words in the palette's link colour and draws the one point rule under them that
//! every browser has trained readers to expect.

use super::map;

/// Whether a run is a link's own words: a picture's `url` is where its bytes come from, not a page
/// to open, so a picture is never underlined.
pub(super) fn opens_something(run: &map::Run) -> bool {
    run.url.is_some() && run.picture.is_none()
}

/// The colour a run is set in. A link gets the one colour that reads as a link on either paper;
/// struck-through text steps back; everything else is the page's own ink.
pub(super) fn ink(run: &map::Run, palette: &crate::theme::Palette) -> egui::Color32 {
    match run.style {
        _ if opens_something(run) => palette.link,
        map::Style::Strike => palette.text3,
        _ => palette.text,
    }
}

/// Draw the hairline under a link, for the pass that paints galleys straight onto a painter.
pub(super) fn underline(painter: &egui::Painter, rect: egui::Rect, colour: egui::Color32) {
    let y = rect.bottom() - 1.0;
    painter.line_segment(
        [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
        egui::Stroke::new(1.0, colour),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(
        style: map::Style, url: Option<&str>, picture: Option<std::ops::Range<usize>>,
    ) -> map::Run {
        map::Run {
            source: 0..4,
            text: "link".to_owned(),
            style,
            url: url.map(str::to_owned),
            picture,
        }
    }

    #[test]
    fn a_link_is_the_palettes_link_colour() {
        let palette = crate::theme::Palette::light();
        assert_eq!(ink(&run(map::Style::Plain, Some("https://a.b"), None), &palette), palette.link);
    }

    #[test]
    fn a_picture_is_not_a_link() {
        let picture = run(map::Style::Plain, Some("pic.png"), Some(0..4));
        assert!(!opens_something(&picture));
        assert_eq!(
            ink(&picture, &crate::theme::Palette::light()),
            crate::theme::Palette::light().text
        );
    }

    #[test]
    fn a_plain_word_keeps_the_pages_ink() {
        let palette = crate::theme::Palette::light();
        assert_eq!(ink(&run(map::Style::Plain, None, None), &palette), palette.text);
        assert_eq!(ink(&run(map::Style::Strike, None, None), &palette), palette.text3);
    }
}
