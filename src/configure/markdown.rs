//! Markdown rendering through `egui_commonmark`, which renders CommonMark with
//! `pulldown-cmark` for parsing and egui for layout.
//!
//! This replaces a hand-written block parser and painter: task lists, tables
//! with alignment, nested lists, code fences with syntax highlighting, footnotes
//! and inline emphasis all come from the library. The configuration only decides
//! the text scale and the suffix set.

use egui::Ui;
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

use super::{Identity, Parameter, Render, RenderConfigure, View};
use just_open::types::document::{Data, Document, Source};

pub struct MarkdownRender {
    cache: CommonMarkCache,
}

impl Render for MarkdownRender {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        let offset = view.scroll_offset;
        let pending = view.scroll_pending;
        let size = view.params.get("size").copied().unwrap_or(14.0);

        // The library follows the ambient text styles, so scaling them is all the "body
        // size" parameter has to do. Same size as the editor, so switching sides does not
        // resize the page.
        {
            let style = ui.style_mut();
            style.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(size));
            style
                .text_styles
                .insert(egui::TextStyle::Small, egui::FontId::proportional(size * 0.85));
            style
                .text_styles
                .insert(egui::TextStyle::Monospace, egui::FontId::monospace(size * 0.92));
            style.spacing.item_spacing = egui::vec2(size * 0.35, size * 0.16);
            // Grid rows (tables) take their minimum height from interact_size.
            style.spacing.interact_size.y = size * 0.82;
        }

        let (markdown, directory): (String, Option<std::path::PathBuf>) = {
            let Data::Text(text) = view.doc.data() else {
                ui.label("not a text document");
                return;
            };
            let directory = match view.doc.source() {
                Source::Direct(path) => path.parent().map(|parent| parent.to_path_buf()),
                _ => None,
            };
            (text.text.clone(), directory)
        };
        // A document's own folder is the base for its relative images: without this, every
        // `![](images/a.png)` looked in the process's working directory and came up blank.
        let markdown = match &directory {
            Some(directory) => resolve_relative_targets(&markdown, directory),
            None => markdown,
        };

        let palette = *view.palette;
        let query = view.query.to_owned();
        let page = ui.make_persistent_id(("markdown", view.doc.size()));
        if !query.is_empty() {
            // The library matches the *rendered* text, so a query never hits a URL or a tag.
            self.cache.update_search_matches(&page, &query);
        }

        let mut viewer = CommonMarkViewer::new()
            .max_image_width(Some(view.width as usize))
            .show_alt_text_on_hover(true)
            .enable_scroll_to_heading(true)
            .search_match_color(palette.find_hit())
            .search_active_match_color(palette.find_current());
        // A dark window must not get a light code fence, so the theme follows the palette.
        viewer = if crate::theme::is_dark() {
            viewer.syntax_theme_dark("base16-ocean.dark")
        } else {
            viewer.syntax_theme_light("InspiredGitHub")
        };

        let mut area = egui::ScrollArea::vertical().id_salt("markdown-view");
        if pending {
            area = area.vertical_scroll_offset(offset);
        }
        let scroll = area.auto_shrink([false, false]).show(ui, |ui| {
            viewer.show_with_id(page, ui, &mut self.cache, &markdown);
        });

        view.scroll_offset = scroll.state.clamped_offset().y;
        view.reached_end = true;
    }

    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }
}

/// Turn relative image and link targets into `file://` URIs under `directory`.
///
/// Only targets that are plainly relative are touched: an `https:`, `mailto:`, `data:` or
/// `#anchor` target is left exactly as written. The URI form is what egui's image loader and
/// the link handler understand.
fn resolve_relative_targets(markdown: &str, directory: &std::path::Path) -> String {
    let mut out = String::with_capacity(markdown.len() + 64);
    let mut rest = markdown;
    while let Some(at) = rest.find("](") {
        out.push_str(&rest[..=at + 1]);
        rest = &rest[at + 2..];
        let Some(end) = rest.find(')') else {
            break;
        };
        let target = &rest[..end];
        out.push_str(&uri_for(target, directory));
        out.push(')');
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

fn uri_for(target: &str, directory: &std::path::Path) -> String {
    let trimmed = target.trim();
    // An anchor, an empty target, anything with a URI scheme (`https:`, `mailto:`, `data:`,
    // `file:`) or an already absolute path needs no help.
    if trimmed.is_empty() || trimmed.starts_with('#') || has_uri_scheme(trimmed) {
        return target.to_owned();
    }
    let path = std::path::Path::new(trimmed);
    let path = if path.is_absolute() { path.to_path_buf() } else { directory.join(path) };
    format!("file:///{}", path.display().to_string().replace('\\', "/"))
}

/// Whether the target starts with a URI scheme, by the grammar rather than by `://`.
///
/// A single letter followed by a colon is a Windows drive (`D:\a.png`), not a scheme.
fn has_uri_scheme(target: &str) -> bool {
    let Some((scheme, _)) = target.split_once(':') else {
        return false;
    };
    scheme.len() > 1
        && scheme.starts_with(|character: char| character.is_ascii_alphabetic())
        && scheme.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '+' | '-' | '.')
        })
}
/// Claims the Markdown suffixes.
#[derive(Clone, Copy, Debug, Default)]
pub struct MarkdownConfigure;

impl Identity for MarkdownConfigure {
    fn name(&self) -> &'static str {
        "Markdown"
    }

    fn suit(&self) -> &'static [&'static str] {
        &["md", "markdown", "mdx"]
    }
}

impl RenderConfigure for MarkdownConfigure {
    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(MarkdownRender { cache: CommonMarkCache::default() }))
    }

    fn parameters(&self) -> Vec<Parameter> {
        super::typography_parameters()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at() -> std::path::PathBuf {
        std::path::PathBuf::from(r"D:\docs")
    }

    #[test]
    fn a_relative_image_becomes_a_file_uri() {
        let out = resolve_relative_targets("![alt](images/a.png)", &at());
        assert_eq!(out, "![alt](file:///D:/docs/images/a.png)");
    }

    #[test]
    fn an_absolute_target_is_left_alone() {
        let source = "![a](https://example.com/a.png) [b](mailto:x@y) [c](#top)";
        assert_eq!(resolve_relative_targets(source, &at()), source);
    }

    #[test]
    fn every_link_is_resolved_not_just_the_first() {
        let out = resolve_relative_targets("[a](one.md) and [b](two.md)", &at());
        assert!(out.contains("file:///D:/docs/one.md"), "{out}");
        assert!(out.contains("file:///D:/docs/two.md"), "{out}");
    }

    #[test]
    fn a_windows_drive_path_is_absolute_not_a_scheme() {
        let out = resolve_relative_targets("![a](D:/pics/a.png)", &at());
        assert_eq!(out, "![a](file:///D:/pics/a.png)");
    }
    #[test]
    fn text_outside_a_link_is_untouched() {
        let source = "plain (parentheses) and [text](x.png) tail";
        let out = resolve_relative_targets(source, &at());
        assert!(out.starts_with("plain (parentheses) and "));
        assert!(out.ends_with(" tail"));
    }
}
