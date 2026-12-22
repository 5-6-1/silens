//! Read-only notes from `settings.conf`: a small inline subset of Markdown, drawn in the page's ink.

use egui::{FontFamily, FontId, RichText, Sense};
use pulldown_cmark::{Event, Parser, Tag, TagEnd};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Look {
    Plain,
    Bold,
    Italic,
    Code,
    Link(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Word {
    pub text: String,
    pub look: Look,
}

/// Split one note into styled runs. Only inline emphasis, code and links are understood; a note
/// is a single line of prose, not a document. Unknown markup stays visible as the reader wrote it.
pub(crate) fn segments(note: &str) -> Vec<Word> {
    let mut words: Vec<Word> = Vec::new();
    let mut bold = false;
    let mut italic = false;
    let mut link: Option<String> = None;
    for event in Parser::new(note) {
        match event {
            Event::Start(Tag::Strong) => bold = true,
            Event::End(TagEnd::Strong) => bold = false,
            Event::Start(Tag::Emphasis) => italic = true,
            Event::End(TagEnd::Emphasis) => italic = false,
            Event::Start(Tag::Link { dest_url, .. }) => link = Some(dest_url.into_string()),
            Event::End(TagEnd::Link) => link = None,
            Event::Text(text) => push(&mut words, text.into_string(), &link, bold, italic, false),
            Event::Code(text) => push(&mut words, text.into_string(), &link, bold, italic, true),
            Event::SoftBreak | Event::HardBreak => {
                push(&mut words, " ".to_owned(), &link, bold, italic, false);
            }
            _ => {}
        }
    }
    words
}

fn push(
    words: &mut Vec<Word>, text: String, link: &Option<String>, bold: bool, italic: bool,
    code: bool,
) {
    if text.is_empty() {
        return;
    }
    let look = if let Some(url) = link {
        Look::Link(url.clone())
    } else if code {
        Look::Code
    } else if bold {
        Look::Bold
    } else if italic {
        Look::Italic
    } else {
        Look::Plain
    };
    if let Some(last) = words.last_mut()
        && last.look == look
    {
        last.text.push_str(&text);
    } else {
        words.push(Word { text, look });
    }
}

pub(crate) fn show(ui: &mut egui::Ui, note: &str) {
    let palette = crate::theme::active();
    let colour = palette.text2;
    let size = egui::TextStyle::Body.resolve(ui.style()).size;
    ui.scope(|ui| {
        // Runs meet without an artificial gap: the words of a sentence stay words.
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.horizontal_wrapped(|ui| {
            for word in segments(note) {
                let rich = match &word.look {
                    Look::Plain => RichText::new(word.text).color(colour),
                    Look::Bold => RichText::new(word.text)
                        .color(colour)
                        .font(FontId::new(size, FontFamily::Name("bold".into()))),
                    Look::Italic => RichText::new(word.text)
                        .color(colour)
                        .font(FontId::new(size, FontFamily::Name("italic".into()))),
                    Look::Code => RichText::new(word.text)
                        .color(palette.text)
                        .font(FontId::new(size, FontFamily::Monospace))
                        .background_color(palette.code_surface()),
                    Look::Link(url) => {
                        let response = ui.add(
                            egui::Label::new(
                                RichText::new(&word.text).color(palette.link).underline(),
                            )
                            .sense(Sense::click())
                            .wrap(),
                        );
                        if response.clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                        }
                        response.on_hover_cursor(egui::CursorIcon::PointingHand);
                        continue;
                    }
                };
                ui.add(egui::Label::new(rich).wrap());
            }
        });
    });
    ui.add_space(2.0);
}

/// One built-in group note from the same translated prose written into `settings.conf`.
pub(crate) fn group(ui: &mut egui::Ui, group: &str) {
    if let Some(note) = crate::settings::settings::notes::text(group) {
        show(ui, &note);
    }
}

/// The closing guide, beneath the last setting, with clickable documentation and issue links.
pub(crate) fn guide(ui: &mut egui::Ui) {
    ui.add_space(12.0);
    ui.separator();
    show(ui, &crate::settings::settings::notes::guide());
}

#[cfg(test)]
#[path = "settings_note_tests.rs"]
mod tests;
