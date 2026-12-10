//! Tests for the highlighter: colours, escaping, a stalled grammar, and the overlay.

mod tests {
    use crate::highlight::*;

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

mod stalled_grammar {
    use crate::highlight::*;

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
        let job = highlighter.job(SOURCE, Some("rs"), egui::FontId::monospace(14.0), 21.0);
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

mod overlay {
    use crate::highlight::*;

    use super::painted;

    fn row(suffix: &str, text: &str) -> egui::text::LayoutJob {
        let highlighter = highlighter();
        let overlay = crate::highlight_overlay::for_token(suffix);
        let mut cursor = highlighter.cursor_with(Some("py"), overlay);
        highlighter.row_job(&mut cursor, text, egui::FontId::monospace(13.0), 19.5)
    }

    #[test]
    fn a_mojo_keyword_the_python_grammar_does_not_know_gets_a_colour() {
        let job = row("mojo", "    var total: Int = 0\n");
        let keyword = painted(&job, "var");
        let plain = painted(&job, "total");
        assert_ne!(keyword, plain, "var painted as an ordinary name");
        assert_ne!(painted(&job, "Int"), plain, "the type painted as an ordinary name");
    }

    #[test]
    fn a_word_inside_a_string_keeps_the_string_colour() {
        let job = row("mojo", "print(\"var\")\n");
        assert_ne!(painted(&job, "var"), painted(&row("mojo", "var x = 0\n"), "var"));
    }

    #[test]
    fn python_files_are_left_alone() {
        // Same grammar, different language: the overlay comes from the file, not from `py`.
        let job = row("py", "var = total\n");
        assert_eq!(painted(&job, "var"), painted(&job, "total"));
    }

    #[test]
    fn a_bare_token_names_the_overlay_for_a_code_block() {
        assert!(crate::highlight_overlay::for_token("mojo").is_some());
        assert!(crate::highlight_overlay::for_token("c0").is_some());
        assert!(crate::highlight_overlay::for_token("py").is_none());
    }
}

/// The colour `needle` gets, as egui will paint it.
pub(super) fn painted(job: &egui::text::LayoutJob, needle: &str) -> egui::Color32 {
    let at = job.text.find(needle).unwrap_or_else(|| panic!("{needle:?} not in {:?}", job.text));
    job.sections
        .iter()
        .find(|section| section.byte_range.start.0 <= at && at < section.byte_range.end.0)
        .map(|section| section.format.color)
        .expect("the offset falls inside a section")
}

#[test]
fn the_theme_takes_its_token_colours_from_the_pack() {
    // A pack states its own syntax colours; the theme has to hand them to syntect, or every pack
    // would keep the colours of whichever theme this module happened to embed.
    for palette in [crate::theme::Palette::light(), crate::theme::Palette::dark()] {
        let theme = super::syntect_theme::theme_for(&palette);
        let highlighter = syntect::highlighting::Highlighter::new(&theme);
        assert_eq!(super::scope_colour(&highlighter, &[]), palette.text);
        assert_eq!(super::scope_colour(&highlighter, &["keyword"]), palette.syntax.keyword);
        assert_eq!(super::scope_colour(&highlighter, &["string"]), palette.syntax.string);
        assert_eq!(super::scope_colour(&highlighter, &["entity.name.type"]), palette.syntax.kind);
        assert_eq!(super::scope_colour(&highlighter, &["constant.numeric"]), palette.syntax.number);
    }
    assert_ne!(
        crate::theme::Palette::light().syntax.keyword,
        crate::theme::Palette::dark().syntax.keyword,
        "the two base palettes must not state the same keyword colour"
    );
}
