//! Syntax highlighting for text tabs.
//!
//! Colors come from syntect's TextMate grammars + a light theme, so the palette
//! matches what Shiki / VS Code produce. Layout is delegated to egui.

use std::sync::{Mutex, OnceLock};

use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId};
use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle, Theme};
use syntect::parsing::{SyntaxReference, SyntaxSet};
use syntect::util::LinesWithEndings;

/// Where the parser stands between two rows.
///
/// A row is painted on its own, but a comment or a string that opens on one row goes on in the
/// next. Parsing every row from a fresh state drops that, and the continuation paints as plain
/// text; carrying one cursor forward keeps the construct coloured across rows.
#[derive(Clone)]
pub struct Cursor {
    parse: syntect::parsing::ParseState,
    paint: syntect::highlighting::HighlightState,
    /// Words the borrowed grammar does not know, for the file this cursor was built for.
    overlay: Option<&'static crate::highlight_overlay::Overlay>,
}

/// The highlighter for the palette in force.
///
/// One per palette: the token colours come from the pack (`Palette::syntax`), so switching packs
/// has to switch the colours with it. Building one takes a moment, and a reader switches packs a
/// handful of times a session, so each palette is kept once built.
pub fn highlighter() -> &'static Highlighter {
    static CACHE: OnceLock<Mutex<Vec<(syntect_theme::Key, &'static Highlighter)>>> =
        OnceLock::new();
    let palette = crate::theme::active();
    let key = syntect_theme::Key::of(palette);
    let cache = CACHE.get_or_init(|| Mutex::new(Vec::new()));
    let mut cache = cache.lock().expect("the highlighter cache is only ever locked briefly");
    if let Some((_, built)) = cache.iter().find(|(known, _)| *known == key) {
        return built;
    }
    let built: &'static Highlighter = Box::leak(Box::new(Highlighter::build(palette)));
    cache.push((key, built));
    built
}

/// One job for a block of code, coloured only when `palette` is the one the highlighter holds.
///
/// The cache is keyed per palette, so asking for another pack's colours would hand back the wrong
/// ones; a caller that gets `None` draws the block without them.
pub(crate) fn fence_job(
    text: &str, lang: Option<&str>, font: FontId, palette: &crate::theme::Palette,
) -> Option<LayoutJob> {
    if syntect_theme::Key::of(palette) != syntect_theme::Key::of(crate::theme::active()) {
        return None;
    }
    Some(highlighter().job(text, lang, font))
}

pub struct Highlighter {
    /// Shared, not owned: the set is built once and the light and dark highlighters both read it.
    syntaxes: &'static SyntaxSet,
    theme: Theme,
    colours: crate::highlight_overlay::Colours,
}

impl Highlighter {
    /// One line of source as HTML with syntect's colours. Text is escaped; spans
    /// are inline styles. Used by the HTML export tests today, and by the browser
    /// surface when it returns.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn html_line(&self, line: &str, extension: Option<&str>) -> String {
        use syntect::highlighting::FontStyle;
        // A meaningless suffix still gets colours when the first line names the
        // language (a shebang, a `<?xml` prologue, ...).
        let syntax = extension
            .and_then(|extension| self.syntaxes.find_syntax_by_extension(extension))
            .or_else(|| self.syntaxes.find_syntax_by_first_line(line))
            .unwrap_or_else(|| self.syntaxes.find_syntax_plain_text());
        let mut highlighter = syntect::easy::HighlightLines::new(syntax, &self.theme);
        let ranges = highlighter.highlight_line(line, self.syntaxes).unwrap_or_default();
        let mut html = String::with_capacity(line.len() + 32);
        for (style, piece) in ranges {
            let escaped = piece.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
            if escaped.is_empty() {
                continue;
            }
            let colour = style.foreground;
            let italic = if style.font_style.contains(FontStyle::ITALIC) {
                "font-style:italic;"
            } else {
                ""
            };
            let bold =
                if style.font_style.contains(FontStyle::BOLD) { "font-weight:600;" } else { "" };
            html.push_str(&format!(
                "<span style=\"color:#{:02x}{:02x}{:02x};{italic}{bold}\">{escaped}</span>",
                colour.r, colour.g, colour.b
            ));
        }
        html
    }

    /// bat's extra syntaxes: syntect's bundled set is much older and its Rust grammar stalls
    /// part-way through a file. The theme is built from the palette, so the token colours belong
    /// to the pack the reader chose.
    fn build(palette: &crate::theme::Palette) -> Self {
        let theme = syntect_theme::theme_for(palette);
        let colours = colours_of(&theme);
        Self { syntaxes: crate::syntax_packs::set(), theme, colours }
    }

    fn syntax(&self, hint: Option<&str>) -> &SyntaxReference {
        // A hint may be an extension (`rs`) or a language name (`Rust`), because the reader types
        // either into the 语法 field. Extension first: that is what a suffix looks like.
        hint.and_then(|hint| {
            self.syntaxes
                .find_syntax_by_extension(hint)
                .or_else(|| self.extension_ignoring_case(hint))
                .or_else(|| self.syntaxes.find_syntax_by_name(hint))
                .or_else(|| {
                    let wanted = hint.to_ascii_lowercase();
                    self.syntaxes
                        .syntaxes()
                        .iter()
                        .find(|syntax| syntax.name.to_ascii_lowercase() == wanted)
                })
        })
        .unwrap_or_else(|| self.syntaxes.find_syntax_plain_text())
    }
    /// An extension bat spells with capitals (`Makefile`, `Cargo.lock`) for a hint we lowercased.
    fn extension_ignoring_case(&self, hint: &str) -> Option<&SyntaxReference> {
        self.syntaxes
            .syntaxes()
            .iter()
            .find(|syntax| syntax.file_extensions.iter().any(|ext| ext.eq_ignore_ascii_case(hint)))
    }
    /// One `LayoutJob` for the whole buffer.
    pub fn job(&self, text: &str, extension: Option<&str>, font: FontId) -> LayoutJob {
        let mut job = LayoutJob::default();
        let line_height = font.size * 1.5;
        let mut highlighter = HighlightLines::new(self.syntax(extension), &self.theme);
        let mut uncoloured_lines = 0usize;
        for line in LinesWithEndings::from(text) {
            // syntect parses "\r\n" poorly: it drops the rest of the file into one
            // plain section. Parse the line with a bare "\n" and restore the "\r"
            // afterwards, so the job text still matches the buffer byte for byte.
            let crlf = line.ends_with("\r\n");
            let parsed = if crlf {
                let mut copy = line.trim_end_matches('\n').to_owned();
                copy.pop();
                copy.push('\n');
                copy
            } else {
                line.to_owned()
            };
            match highlighter.highlight_line(&parsed, self.syntaxes) {
                Ok(ranges) => {
                    let last = ranges.len().saturating_sub(1);
                    if ranges.len() == 1 {
                        uncoloured_lines += 1;
                    } else {
                        uncoloured_lines = 0;
                    }
                    for (index, (style, piece)) in ranges.into_iter().enumerate() {
                        let mut format = format(style, &font);
                        format.line_height = Some(line_height);
                        if crlf
                            && index == last
                            && let Some(body) = piece.strip_suffix('\n')
                        {
                            job.append(body, 0.0, format.clone());
                            job.append("\r\n", 0.0, format);
                            continue;
                        }
                        job.append(piece, 0.0, format);
                    }
                }
                Err(_) => {
                    let mut format = TextFormat::simple(font.clone(), crate::theme::text());
                    format.line_height = Some(line_height);
                    job.append(line, 0.0, format);
                }
            }
            // A stalled grammar eats the rest of the file; start over so the next
            // lines get their colours back.
            if uncoloured_lines >= 3 {
                highlighter = HighlightLines::new(self.syntax(extension), &self.theme);
                uncoloured_lines = 0;
            }
        }
        match extension.and_then(crate::highlight_overlay::for_token) {
            Some(overlay) => crate::highlight_overlay::paint(&job, overlay, self.colours),
            None => job,
        }
    }

    /// A cursor with an overlay: the words come from the file, not from its grammar.
    pub fn cursor_with(
        &self, hint: Option<&str>, overlay: Option<&'static crate::highlight_overlay::Overlay>,
    ) -> Cursor {
        let (paint, parse) = HighlightLines::new(self.syntax(hint), &self.theme).state();
        Cursor { parse, paint, overlay }
    }

    /// One row coloured from `cursor`, which is left standing at the start of the next row.
    pub fn row_job(&self, cursor: &mut Cursor, text: &str, font: FontId) -> LayoutJob {
        let line_height = font.size * 1.5;
        let mut job = LayoutJob::default();
        let mut lines =
            HighlightLines::from_state(&self.theme, cursor.paint.clone(), cursor.parse.clone());
        // A row handed over without its break parses as if the file went on, and a `//` comment
        // would swallow every row below it; parse the break it has in the file, then drop it
        // again so the job text still matches the buffer. The CRLF caveat from `job` applies too:
        // parse a bare "\n" and put the "\r" back.
        let crlf = text.ends_with("\r\n");
        let body = if crlf {
            &text[..text.len() - 2]
        } else if let Some(body) = text.strip_suffix('\n') {
            body
        } else {
            text
        };
        let mut parsed = String::with_capacity(body.len() + 1);
        parsed.push_str(body);
        parsed.push('\n');
        match lines.highlight_line(&parsed, self.syntaxes) {
            Ok(ranges) => {
                let last = ranges.len().saturating_sub(1);
                for (index, (style, piece)) in ranges.into_iter().enumerate() {
                    let mut format = format(style, &font);
                    format.line_height = Some(line_height);
                    if index == last {
                        job.append(piece.strip_suffix('\n').unwrap_or(piece), 0.0, format.clone());
                        if crlf {
                            job.append("\r\n", 0.0, format);
                        }
                        continue;
                    }
                    job.append(piece, 0.0, format);
                }
            }
            Err(_) => {
                let mut format = TextFormat::simple(font.clone(), crate::theme::text());
                format.line_height = Some(line_height);
                job.append(text, 0.0, format);
            }
        }
        if let Some(overlay) = cursor.overlay {
            job = crate::highlight_overlay::paint(&job, overlay, self.colours);
        }
        let (paint, parse) = lines.state();
        cursor.paint = paint;
        cursor.parse = parse;
        job
    }
}

/// The colours an overlay paints with, taken from the active theme's own scopes.
fn colours_of(theme: &Theme) -> crate::highlight_overlay::Colours {
    let highlighter = syntect::highlighting::Highlighter::new(theme);
    crate::highlight_overlay::Colours {
        plain: scope_colour(&highlighter, &[]),
        // syntect compares a selector against ONE stack entry, atom by atom, so a scope has to be
        // spelled the way the grammar spells it: a single dotted name, not its separate parts.
        keyword: scope_colour(&highlighter, &["keyword"]),
        kind: scope_colour(&highlighter, &["entity.name.type"]),
    }
}

fn scope_colour(highlighter: &syntect::highlighting::Highlighter<'_>, path: &[&str]) -> Color32 {
    use syntect::parsing::Scope;
    let stack: Vec<Scope> = path.iter().filter_map(|part| Scope::new(part).ok()).collect();
    let style = highlighter.style_for_stack(&stack);
    Color32::from_rgb(style.foreground.r, style.foreground.g, style.foreground.b)
}

fn format(style: syntect::highlighting::Style, font: &FontId) -> TextFormat {
    TextFormat {
        font_id: font.clone(),
        // A taller row keeps edit mode from looking cramped next to the
        // renderers, which space their paragraphs out.
        line_height: Some(font.size * 1.5),
        color: Color32::from_rgb(style.foreground.r, style.foreground.g, style.foreground.b),
        italics: style.font_style.contains(FontStyle::ITALIC),
        ..Default::default()
    }
}

#[cfg(test)]
#[path = "highlight_tests.rs"]
mod highlight_tests;

#[path = "highlight_syntect.rs"]
mod syntect_theme;
