//! What a painted row is made of: the window it takes and the colours it keeps.

use super::*;

fn job() -> egui::text::LayoutJob {
    let format = |color| egui::TextFormat {
        font_id: egui::FontId::monospace(10.0),
        color,
        ..Default::default()
    };
    let mut job = egui::text::LayoutJob::default();
    job.append("ab", 0.0, format(egui::Color32::RED));
    job.append("cdef", 0.0, format(egui::Color32::GREEN));
    job
}

#[test]
fn a_slice_keeps_the_colours_of_the_part_it_takes() {
    let sliced = slice_job(&job(), 1, 5);
    assert_eq!(sliced.text, "bcde");
    assert_eq!(sliced.sections.len(), 2, "red then green");
    assert_eq!(sliced.sections[0].format.color, egui::Color32::RED);
    assert_eq!(sliced.sections[1].format.color, egui::Color32::GREEN);
}

#[test]
fn a_slice_of_the_whole_job_is_the_whole_job() {
    let sliced = slice_job(&job(), 0, 6);
    assert_eq!(sliced.text, "abcdef");
    assert_eq!(sliced.sections.len(), 2);
}

#[test]
fn a_window_is_a_character_range() {
    let cells = super::super::visual_row::RowCells::at(
        "abcdef",
        0,
        None,
        super::super::wrap::Metrics::estimate(13.0),
        64,
    );
    assert_eq!((cells.first.get(), cells.end.get()), (0, 6));
    assert_eq!(cells.end.get() - cells.first.get(), 6);
}

#[test]
fn a_window_stops_at_the_painted_width() {
    // The parser is handed the whole row; the painter still stops where the screen does.
    let cells = super::super::visual_row::RowCells::at(
        "abcdef",
        0,
        None,
        super::super::wrap::Metrics::estimate(13.0),
        3,
    );
    assert_eq!((cells.first.get(), cells.end.get()), (0, 3));
    assert_eq!(cells.slice("abcdef"), "abc");
}

/// The colour of the section that holds `needle`, as egui will paint it.
fn colour_of(job: &egui::text::LayoutJob, needle: &str) -> egui::Color32 {
    let at = job.text.find(needle).expect("the needle is on the row");
    job.sections
        .iter()
        .find(|section| section.byte_range.start.0 <= at && at < section.byte_range.end.0)
        .map(|section| section.format.color)
        .expect("the offset falls inside a section")
}

/// Colour row 1 and then row 2 of `doc`, reading each row `chars` characters deep.
fn row_below(doc: &Doc, chars: usize) -> egui::Color32 {
    let font = egui::FontId::monospace(13.0);
    let mut rows = super::super::syntax_rows::SyntaxRows::default();
    let opening = doc.line_prefix(1, chars);
    let _ = rows.job(
        "rs",
        doc,
        chars,
        1,
        &opening,
        super::super::syntax_rows::Face { font: font.clone(), line_height: 19.5, offset: 0 },
    );
    let below = doc.line_prefix(2, chars);
    let job = rows.job(
        "rs",
        doc,
        chars,
        2,
        &below,
        super::super::syntax_rows::Face { font, line_height: 19.5, offset: 0 },
    );
    colour_of(&job, "let")
}

#[test]
fn a_row_cut_inside_a_string_does_not_colour_the_row_below() {
    // Row 1 opens a string longer than one screen; row 2 is ordinary code. Read only as deep
    // as the window, the string never closes, and row 2 was painted as if it were a string too
    // — the whole screen below the first row. The painter asks for the whole row instead.
    let long = format!("    let s = \"{}\";", "abcdefghij".repeat(30));
    let doc = Doc::new(format!("fn head() {{\n{long}\n    let a = 1;\n}}\n"));
    let wide = 40;
    assert!(long.chars().count() > wide, "the row is longer than the window");
    let keyword = row_below(&doc, PARSE_CHARS);
    assert_eq!(
        keyword,
        colour_of(
            &crate::highlight::highlighter().job(
                "    let a = 1;",
                Some("rs"),
                egui::FontId::monospace(13.0),
                19.5
            ),
            "let"
        ),
        "the row below is coloured as though it were read alone"
    );
    assert_ne!(keyword, row_below(&doc, wide), "read at the window's width the string is cut open");
}
