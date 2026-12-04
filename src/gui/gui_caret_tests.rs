//! Where the caret is *painted*, checked against the glyph it covers.
//!
//! The reader's report was never "the model is wrong" but "what I see is in the wrong place", so a
//! check that reads the model back (as `view_snapshot` does) cannot prove anything: it agrees with
//! itself. This probe walks the frame's own [`egui::Shape`] list — the caret rectangles the painter
//! emitted and the galleys the rows emitted — and asserts every block sits exactly on the cell its
//! character occupies, for a battery of motions.

use egui::{Event, Pos2, Rect, vec2};

pub(crate) fn app_with(text: &str) -> crate::App {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(crate::app::doc::Doc::new(text.to_owned())),
            saved: crate::Snapshot::of(text, false),
            ..Default::default()
        },
        ..Default::default()
    });
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    app
}

pub(crate) fn frame(
    ctx: &egui::Context, app: &mut crate::App, events: Vec<Event>,
) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
        focused: true,
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.viewer_body(ui, true))
}

/// One painted run of text: where it starts and what it laid out.
pub(crate) struct Drawn {
    pub(crate) pos: Pos2,
    pub(crate) galley: std::sync::Arc<egui::Galley>,
}

pub(crate) fn shapes(out: &egui::FullOutput) -> (Vec<egui::Rect>, Vec<Drawn>) {
    let mut rects = Vec::new();
    let mut drawn = Vec::new();
    for clipped in &out.shapes {
        match &clipped.shape {
            egui::Shape::Rect(rect) => rects.push(rect.rect),
            egui::Shape::Text(text) => {
                drawn.push(Drawn { pos: text.pos, galley: text.galley.clone() });
            }
            _ => {}
        }
    }
    (rects, drawn)
}

/// The caret blocks a frame painted, told apart from selection bands by their colour.
///
/// `viewer_caret` fills the primary block with `palette.cursor()` and an extra selection's block
/// with `cursor().gamma_multiply(0.4)`; a band uses the selection colour. Width alone cannot tell
/// them apart: a reverse range (hx's `T a`) paints a two-column band AND a one-column block.
pub(crate) fn carets(out: &egui::FullOutput, row_h: f32) -> Vec<egui::Rect> {
    let ink = crate::theme::active().cursor();
    let extra = ink.gamma_multiply(0.4);
    let mut found = Vec::new();
    for clipped in &out.shapes {
        if let egui::Shape::Rect(rect) = &clipped.shape
            && (rect.rect.height() - row_h).abs() < 0.5
        {
            // A block in normal/select mode, a thin bar in insert mode: the insert caret is a bar
            // the way hx's is, and it takes the text colour rather than the block's ink.
            let block = rect.fill == ink || rect.fill == extra;
            let bar = rect.rect.width() < 2.5 && rect.fill == crate::theme::active().text;
            if block || bar {
                found.push(rect.rect);
            }
        }
    }
    found
}

/// The glyph cell the caret rect covers, read from the painted galley of that row — not from the
/// model.
struct Cell {
    ch: char,
    left: f32,
    right: f32,
    /// Past the last glyph, where hx draws a half block: the cell is the line's end.
    tail: bool,
    /// The row's painted band, so the block can be checked vertically too.
    top: f32,
    height: f32,
}

fn cell_under(out: &egui::FullOutput, caret: egui::Rect, row_h: f32) -> Cell {
    let (_, drawn) = shapes(out);
    // The row's own galley: it starts left of the caret, carries the whole line, and its top is
    // the caret's top. The gutter number sits on the same row but is not at that x.
    let row = drawn.iter().find(|item| {
        let rect = Rect::from_min_size(item.pos, item.galley.size());
        (rect.top() - caret.top()).abs() < 0.6 && rect.left() <= caret.left() + 0.6
    });
    let Some(row) = row else {
        // An empty row draws no galley at all, so borrow the text origin from the row next to it:
        // the widest-left galley there is the line, not its gutter number.
        let origin = drawn
            .iter()
            .filter(|item| {
                let dy = (item.pos.y - (caret.top() - row_h)).abs();
                let below = (item.pos.y - (caret.top() + row_h)).abs();
                dy.min(below) < 1.5
            })
            .map(|item| item.pos.x)
            .reduce(f32::max)
            .unwrap_or_else(|| panic!("no row galley beside the caret at {caret:?}"));
        return Cell {
            ch: ' ',
            left: origin,
            right: origin + row_h * 0.5,
            tail: true,
            top: caret.top(),
            height: caret.height(),
        };
    };

    let row_right = row.pos.x + row.galley.size().x;
    if caret.left() >= row_right - 0.6 {
        // `A` puts the caret after the last character, where hx paints a half block.
        return Cell {
            ch: ' ',
            left: row_right,
            right: row_right + row_h * 0.5,
            tail: true,
            top: row.pos.y,
            height: row.galley.size().y,
        };
    }
    let inside = vec2(caret.left() - row.pos.x + 0.5, row.galley.size().y * 0.5);
    let index: usize = row.galley.cursor_from_pos(inside).index.into();
    let text = row.galley.text();
    let count = text.chars().count();
    let ch = text.chars().nth(index).unwrap_or(' ');
    // The cell spans from this character's own insertion point to the next one's.
    let left = row.pos.x + row.galley.pos_from_cursor(egui::text::CCursor::new(index)).left();
    let right = if index + 1 < count {
        row.pos.x + row.galley.pos_from_cursor(egui::text::CCursor::new(index + 1)).left()
    } else {
        row_right
    };
    Cell { ch, left, right, tail: false, top: row.pos.y, height: row.galley.size().y }
}

/// Every painted caret must sit on the left edge of the glyph it covers.
fn assert_carets_land_on_glyphs(out: &egui::FullOutput, row_h: f32, what: &str) -> Vec<char> {
    let blocks = carets(out, row_h);
    assert!(!blocks.is_empty(), "{what}: a caret is painted");
    let mut covered = Vec::new();
    for block in blocks {
        let Cell { ch, left, right, tail, top, height } = cell_under(out, block, row_h);
        assert!(
            (block.left() - left).abs() < 0.6,
            "{what}: the block starts at {:.1} but its glyph '{ch}' starts at {left:.1}: {block:?}",
            block.left()
        );
        // The block covers the row's whole band, so its top is the row's top and its height is the
        // row height. A block that starts a few points higher than the text it covers is the
        // reader's "the caret sits one step too high".
        assert!(
            (block.top() - top).abs() < 0.6,
            "{what}: the block starts at y {:.1} but the row starts at y {top:.1}: {block:?}",
            block.top()
        );
        assert!(
            (block.height() - row_h).abs() < 0.6,
            "{what}: the block is {:.1} tall, not the row height {row_h}",
            block.height()
        );
        let _ = height;
        // The cell is one glyph wide, unless it is the half block at the end of the line.
        let widest = if tail { row_h * 0.5 } else { (right - left).max(row_h * 0.5) };
        assert!(
            block.right() <= left + widest + 0.6,
            "{what}: the block ends at {:.1}, past its glyph '{ch}' at {right:.1}",
            block.right()
        );
        covered.push(ch);
    }
    covered
}

#[test]
fn every_caret_sits_on_the_glyph_it_covers() {
    // The reader's worry is the one thing a model-level test can never see: the block drawn
    // somewhere other than the character it is on. Each case here is a key sequence whose caret
    // earlier rounds got wrong, and each is checked against the painted galleys.
    let row_h = 19.5;
    let cases: &[(&str, &str, &str)] = &[
        ("plain start", "alpha beta gamma\ndelta\n", ""),
        ("three right", "alpha beta gamma\ndelta\n", "l l l"),
        ("end of line", "alpha beta gamma\ndelta\n", "$"),
        ("start of line", "alpha beta gamma\ndelta\n", "$ 0"),
        ("first non blank", "  indented\ndelta\n", "$ ^"),
        ("word forward", "alpha beta gamma\ndelta\n", "w"),
        ("word forward twice", "alpha beta gamma\ndelta\n", "w w"),
        ("word end", "alpha beta gamma\ndelta\n", "e"),
        ("word back", "alpha beta gamma\ndelta\n", "$ b"),
        ("find char", "alpha beta gamma\ndelta\n", "f g"),
        ("till char", "alpha beta gamma\ndelta\n", "t g"),
        ("find back", "alpha beta gamma\ndelta\n", "$ F a"),
        ("till back", "alpha beta gamma\ndelta\n", "$ T a"),
        ("down a line", "alpha beta gamma\ndelta\n", "j"),
        ("down and up", "alpha beta gamma\ndelta\n", "j j k"),
        ("line end insert", "alpha beta gamma\ndelta\n", "A Esc"),
        ("line start insert", "alpha beta gamma\ndelta\n", "I Esc"),
        ("open below", "alpha beta gamma\ndelta\n", "o Esc"),
        ("open above", "alpha beta gamma\ndelta\n", "O Esc"),
        ("delete a char", "alpha beta gamma\ndelta\n", "d"),
        ("select a line", "alpha beta gamma\ndelta\n", "x"),
        ("select two lines", "alpha beta gamma\ndelta\n", "x j"),
        ("visual mode", "alpha beta gamma\ndelta\n", "v l l"),
        ("visual to end", "alpha beta gamma\ndelta\n", "v $"),
        ("cjk line", "中文测试行\n第二行\n", "l l"),
        ("cjk end", "中文测试行\n第二行\n", "$"),
        ("cjk word", "中文 测试 行\n", "w"),
        ("tab indent", "\tabc\n\tdef\n", "l"),
        ("tab line end", "\tabc\n\tdef\n", "$"),
        ("empty line", "a\n\nb\n", "j"),
        ("empty line below", "a\n\nb\n", "j j"),
        ("goto last line", "a\nb\nc\nd\n", "g e"),
        ("goto first line", "a\nb\nc\nd\n", "g g"),
        ("two cursors", "one two three\nfour five six\n", "C"),
        ("two cursors typed", "one two three\nfour five six\n", "C w c X Esc"),
        ("match word", "one two three\nfour five six\n", "C A-k"),
        ("indent and back", "one\ntwo\n", ">"),
        ("long line scrolled", &long_line(), "$"),
        ("long line back", &long_line(), "$ 0"),
        ("long line insert", &long_line(), "$ a Esc"),
        ("long line visual", &long_line(), "v $"),
        ("long cjk scrolled", &long_cjk(), "$"),
        ("search scrolls", &long_line(), "/ w o r d 3 5 Enter"),
        ("search then n", &long_line(), "/ w o r d 0 1 Enter n"),
        ("page down", &paged(), "C-d"),
        ("page down twice", &paged(), "C-d C-d"),
        ("page up", &paged(), "C-d C-d C-u"),
        ("select all", "alpha beta gamma\ndelta\n", "%"),
        ("select all long", &long_line(), "%"),
        ("count goto", &paged(), "2 0 g g"),
        ("down to empty tail", "a\n\n", "j"),
        // The reader's "the caret does not follow what I type": in insert mode the block is drawn
        // from the helix selection, and single-caret typing never touched it, so the caret froze
        // where insert started while the characters went in at the real position.
        ("insert typing", "alpha beta\n", "i a b"),
        ("insert typing at the end", "alpha\n", "A x y"),
        ("insert after undo", "abc\n", "A x Esc u i z"),
    ];
    for (what, text, spec) in cases {
        let ctx = egui::Context::default();
        let mut app = app_with(text);
        let mut out = frame(&ctx, &mut app, Vec::new());
        if !spec.is_empty() {
            for event in crate::app::control_keys::parse(spec).expect("a key spec") {
                out = frame(&ctx, &mut app, vec![event]);
            }
        }
        let covered = assert_carets_land_on_glyphs(&out, row_h, what);
        eprintln!("{what:<20} keys {spec:<20} covers {covered:?}");
    }
}

/// The inverted character must sit on the row's own baseline.
///
/// The reader's report was "the caret area looks one step too high". The block was on the row's
/// band, but the character drawn inside it had been laid out on its own, with its own line height,
/// so its baseline sat a few points above the text beside it.
#[test]
fn the_inverted_glyph_shares_the_rows_baseline() {
    let ctx = egui::Context::default();
    let mut app = app_with("alpha beta gamma\ndelta\n");
    let out = frame(&ctx, &mut app, Vec::new());
    let (_, drawn) = shapes(&out);
    let row = drawn
        .iter()
        .find(|item| item.galley.text().starts_with("alpha"))
        .expect("the row is painted");
    let block = carets(&out, 19.5).into_iter().next().expect("a caret is painted");
    let inverted = drawn
        .iter()
        .find(|item| item.galley.text() == "a" && (item.pos.x - block.left()).abs() < 0.6)
        .expect("the covered character is drawn a second time");
    assert!(
        (inverted.pos.y - row.pos.y).abs() < 0.6,
        "the inverted glyph starts at y {:.1}, the row at y {:.1}",
        inverted.pos.y,
        row.pos.y
    );
    assert!(
        (inverted.galley.size().y - row.galley.size().y).abs() < 0.6,
        "the inverted glyph has a {:.1} line box, the row {:.1}",
        inverted.galley.size().y,
        row.galley.size().y
    );
}

/// A line long enough that `$` has to scroll it into view.
fn long_line() -> String {
    let mut text = String::new();
    for i in 0..40 {
        text.push_str(&format!("word{i:02} "));
    }
    text.push('\n');
    text.push_str("short\n");
    text
}

/// A long line of wide characters: two cells each, so the scroll arithmetic cannot assume one.
fn long_cjk() -> String {
    let mut text = String::new();
    for i in 0..30 {
        text.push_str(&format!("汉字{i:02}"));
    }
    text.push('\n');
    text.push_str("短行\n");
    text
}

/// Enough rows that `Ctrl-d` and `Ctrl-u` page through them.
fn paged() -> String {
    let mut text = String::new();
    for i in 0..40 {
        text.push_str(&format!("line {i:02} of the page\n"));
    }
    text
}
