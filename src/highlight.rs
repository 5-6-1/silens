//! Syntax highlighting for text tabs.
//!
//! Colors come from syntect's TextMate grammars + a light theme, so the palette
//! matches what Shiki / VS Code produce. Layout is delegated to egui.

use std::sync::OnceLock;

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
}

/// Highlighting a whole buffer costs O(len); above this size text is shown
/// uncoloured so opening a huge file stays instant.
pub fn highlighter() -> &'static Highlighter {
    // Two caches: the light and dark theme sets differ, and building either takes
    // a moment, so both stay warm once used.
    static LIGHT: OnceLock<Highlighter> = OnceLock::new();
    static DARK: OnceLock<Highlighter> = OnceLock::new();
    if crate::theme::snapshot_is_dark() {
        DARK.get_or_init(Highlighter::load)
    } else {
        LIGHT.get_or_init(Highlighter::load)
    }
}

pub struct Highlighter {
    syntaxes: SyntaxSet,
    theme: Theme,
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
        let ranges = highlighter.highlight_line(line, &self.syntaxes).unwrap_or_default();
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

    /// bat's extra syntaxes and themes: syntect's bundled set is much older and
    /// its Rust grammar stalls part-way through a file. The theme follows the
    /// application palette, so a dark window gets a dark token set.
    fn load() -> Self {
        let themes = two_face::theme::extra();
        let name = if crate::theme::is_dark() {
            two_face::theme::EmbeddedThemeName::MonokaiExtended
        } else {
            two_face::theme::EmbeddedThemeName::MonokaiExtendedLight
        };
        let theme = themes.get(name).clone();
        Self { syntaxes: two_face::syntax::extra_newlines(), theme }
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
            match highlighter.highlight_line(&parsed, &self.syntaxes) {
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
        job
    }

    /// A cursor at the start of a document.
    pub fn cursor(&self, hint: Option<&str>) -> Cursor {
        let (paint, parse) = HighlightLines::new(self.syntax(hint), &self.theme).state();
        Cursor { parse, paint }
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
        match lines.highlight_line(&parsed, &self.syntaxes) {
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
        let (paint, parse) = lines.state();
        cursor.paint = paint;
        cursor.parse = parse;
        job
    }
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
mod tests {
    use super::*;

    #[test]
    fn html_line_carries_syntect_colours() {
        let highlighter = highlighter();
        let html = highlighter.html_line("fn main() { let x = 1; }", Some("rs"));
        assert!(html.contains("color:#"), "no colour spans: {html}");
        assert!(html.contains("span"), "no spans at all: {html}");
    }

    #[test]
    fn html_line_escapes_markup() {
        let highlighter = highlighter();
        let html = highlighter.html_line("let s = \"<b>&\";", Some("rs"));
        assert!(!html.contains("<b>"), "raw markup leaked: {html}");
        assert!(html.contains("&lt;b&gt;"), "not escaped: {html}");
    }
}

#[cfg(test)]
mod stalled_grammar {
    use super::*;

    /// The exact shape that used to lose colour: the bundled Rust grammar stalls
    /// after `Ok(())` and drops everything below into one plain run.
    const SOURCE: &str = r##"#[path = "../astra.rs"]
mod strategy;
use hex_territory::{Agent, StateView};
use std::io::{self, BufRead, Write};
use strategy::Astra;

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut bot = Astra::default();
    let input = io::stdin();
    let mut output = io::BufWriter::new(io::stdout().lock());
    for line in input.lock().lines() {
        let view: StateView = serde_json::from_str(&line?)?;
        let action = bot.act(&view);
        serde_json::to_writer(&mut output, &action)?;
        writeln!(output)?;
        output.flush()?;
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("astra: {error}");
        std::process::exit(1);
    }
}
"##;

    #[test]
    fn colour_survives_a_grammar_stall() {
        let highlighter = highlighter();
        let job = highlighter.job(SOURCE, Some("rs"), egui::FontId::monospace(14.0));
        let mut seen = std::collections::HashSet::new();
        for section in &job.sections {
            seen.insert(section.format.color.to_array());
        }
        let longest = job
            .sections
            .iter()
            .map(|section| section.byte_range.end.0 - section.byte_range.start.0)
            .max()
            .unwrap_or(0);
        println!("colours={} longest={longest}", seen.len());
        let total = job.text.len();
        let tail = job
            .sections
            .iter()
            .filter(|section| section.byte_range.end.0 > total.saturating_sub(140))
            .count();
        println!("colours={} longest={longest} tail_sections={tail}", seen.len());
        assert!(seen.len() >= 5, "only {} colours", seen.len());
        assert!(tail >= 3, "the last lines are one flat run ({tail} sections)");
    }
}
