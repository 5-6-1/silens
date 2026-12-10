//! A fenced code block's own row and paper, measured like the reference viewer.

use super::flow::Drawn;
use super::map;

/// Start a fence at `y`. The returned run records the whole surface's width; it is not source
/// text, so its empty source range can never select or edit the fence's delimiters.
/// The size the fence's language row is set at: one text step under the code it names.
///
/// Both the row's height and the field drawn on it are measured with this, so the two cannot
/// disagree about how tall the row is — a field a fraction larger than its row spills past the
/// hairline under it.
pub(super) fn label_size(style: &egui::Style) -> f32 {
    egui::TextStyle::Small.resolve(style).size
}

/// Air inside the paper above the row's word.
///
/// The row used to start exactly on the paper's top edge, so the word sat on the rounded corner and
/// read as clipped, with the first line of code right under it. This pad is what makes the row a row.
pub(super) const TOP: f32 = 6.0;

pub(crate) fn start(
    ui: &mut egui::Ui, block: &map::Block, index: usize, origin: egui::Pos2, width: f32,
) -> Drawn {
    let language = block.lang.as_deref().filter(|language| !language.is_empty());
    // The row names the language in one step less than the code it describes, and it is that
    // step — not a fraction of the body size — that the reference viewer's row is measured by.
    let label = label_size(ui.style());
    // The row is always there: a fence with no language still has a place to name one, and the
    // separator under it is what tells the code apart from the row that describes it.
    let height = label + 4.0;
    let rect =
        egui::Rect::from_min_size(egui::pos2(origin.x, origin.y + TOP), egui::vec2(width, height));
    // Nothing is painted here. The word on this row is a field and the button beside it is a
    // widget, and both have to exist on every frame — a repaint hands these rectangles back
    // without laying the page out again, so anything painted only in the layout pass vanishes.
    Drawn {
        run: map::Run {
            text: language.unwrap_or_default().to_owned(),
            source: block.source.start..block.source.start,
            style: map::Style::Plain,
            url: None,
            picture: None,
        },
        rect,
        block: index,
        galley: None,
        cell: None,
    }
}

/// The reference fence's copy button lives on the language row and copies the visible code.
pub(super) fn copy_button(ui: &mut egui::Ui, block: &map::Block, row: egui::Rect) {
    let spacing = ui.spacing();
    let position = egui::pos2(
        row.right() - spacing.icon_width * 0.5 - spacing.button_padding.x,
        row.center().y,
    );
    let id = ui.make_persistent_id(("markdown-copy", block.source.start));
    let copied = ui.memory_mut(|memory| *memory.data.get_temp_mut_or_default::<bool>(id));
    let response = ui
        .put(
            egui::Rect { min: position, max: position },
            egui::Button::new(if copied { "✔" } else { "🗐" })
                .small()
                .frame(false)
                .fill(egui::Color32::TRANSPARENT),
        )
        .on_hover_cursor(ui.visuals().interact_cursor.unwrap_or(egui::CursorIcon::Default));
    if copied && !response.hovered() {
        ui.memory_mut(|memory| *memory.data.get_temp_mut_or_default(id) = false);
    }
    if response.clicked() {
        ui.memory_mut(|memory| *memory.data.get_temp_mut_or_default(id) = true);
        ui.copy_text(block.text());
    }
}

/// Lay out the code as one highlighted galley. Splitting it into parser events would lose the
/// grammar state between rows; one run also keeps every glyph connected to its source byte.
pub(crate) fn body(
    ui: &mut egui::Ui, block: &map::Block, index: usize, origin: egui::Pos2, width: f32, size: f32,
) -> (Drawn, f32) {
    let area = egui::Rect::from_min_size(origin, egui::vec2(width.max(40.0), f32::INFINITY));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
    // A line longer than the column wraps rather than running off the paper: the source keeps its
    // own line, the page shows it in as many rows as the width needs. Breaking anywhere is what a
    // reader of code expects — an identifier has no space to break at.
    // Leading for a rendered page, not the measured row height: a code block is typeset like the
    // prose around it. The plain viewer measures instead, because there a row *is* one file line.
    let mut job = job(block, size, size * 1.5);
    job.wrap.max_width = area.width();
    job.wrap.break_anywhere = true;
    let galley = ui.ctx().fonts_mut(|fonts| fonts.layout_job(job));
    let response = child.add(egui::Label::new(galley.clone()).selectable(false));
    let run = source_run(block);
    let bottom = response.rect.bottom();
    (Drawn { run, rect: response.rect, block: index, galley: Some(galley), cell: None }, bottom)
}

fn job(block: &map::Block, size: f32, line_height: f32) -> egui::text::LayoutJob {
    crate::text::highlight::highlighter().job(
        &block.text(),
        block.lang.as_deref(),
        // Code is the body's own size: a reader who picked 13 to read at should not find the one
        // part of the page they must read most carefully set a point smaller.
        egui::FontId::monospace(size),
        line_height,
    )
}

fn source_run(block: &map::Block) -> map::Run {
    let start = block.runs.first().map_or(block.source.start, |run| run.source.start);
    let end = block.runs.last().map_or(start, |run| run.source.end);
    map::Run {
        text: block.text(),
        source: start..end,
        style: map::Style::Code,
        url: None,
        picture: None,
    }
}

/// Paint the surface and the language row's separator below the code. The real flow provides an
/// anchor; the source-only estimator keeps its older, text-sized fallback for caret tests.
pub(crate) fn chrome(
    anchor: Option<&Drawn>, area: egui::Rect, palette: &crate::theme::Palette,
) -> Vec<(egui::Rect, egui::Color32)> {
    let Some(anchor) = anchor else {
        return vec![(
            egui::Rect::from_min_max(
                egui::pos2(area.left() - 8.0, area.top() - 4.0),
                egui::pos2(area.right() + 8.0, area.bottom() + 4.0),
            ),
            palette.code_surface(),
        )];
    };
    let surface = egui::Rect::from_min_max(
        egui::pos2(anchor.rect.left(), anchor.rect.top() - TOP),
        egui::pos2(anchor.rect.right(), area.bottom() + 8.0),
    );
    let mut furniture = vec![(surface, palette.code_surface())];
    if anchor.rect.height() > 0.0 {
        furniture.push((
            egui::Rect::from_min_size(
                egui::pos2(surface.left(), anchor.rect.bottom()),
                egui::vec2(surface.width(), 1.0),
            ),
            palette.border,
        ));
    }
    furniture
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_language_row_and_paper_use_the_reference_insets() {
        let context = egui::Context::default();
        let source = "```rust\nfn main() {}\n```\n";
        let blocks = map::blocks(source);
        let mut anchor = None;
        let output = crate::test_frame::run(&context, Default::default(), |ui| {
            anchor = Some(start(ui, &blocks[0], 0, egui::pos2(20.0, 30.0), 300.0));
        });
        let anchor = anchor.expect("a fence anchor");
        let label = label_size(&egui::Style::default());
        assert_eq!(anchor.run.text, "rust");
        assert!(anchor.run.source.is_empty());
        assert_eq!(
            anchor.rect,
            egui::Rect::from_min_size(egui::pos2(20.0, 30.0 + TOP), egui::vec2(300.0, label + 4.0))
        );
        let code = egui::Rect::from_min_size(egui::pos2(30.0, 54.0), egui::vec2(100.0, 20.0));
        let furniture = chrome(Some(&anchor), anchor.rect.union(code), crate::theme::active());
        assert_eq!(furniture.len(), 2);
        assert_eq!(furniture[0].0.left(), 20.0);
        assert_eq!(furniture[0].0.right(), 320.0);
        assert_eq!(furniture[0].0.top(), 30.0);
        assert_eq!(furniture[0].0.bottom(), code.bottom() + 8.0);
        assert_eq!(furniture[1].0.top(), anchor.rect.bottom());
        assert_eq!(furniture[1].0.width(), 300.0);
        // The word itself is a text field, so the layout pass does not paint it: the field is
        // created by `flow_code_row::row`, which draws it on every frame including repaints.
        assert!(!output.shapes.iter().any(|shape| has_text(&shape.shape, "rust")));
    }

    fn has_text(shape: &egui::Shape, needle: &str) -> bool {
        match shape {
            egui::Shape::Text(text) => text.galley.text().contains(needle),
            egui::Shape::Vec(shapes) => shapes.iter().any(|shape| has_text(shape, needle)),
            _ => false,
        }
    }

    #[test]
    fn highlighted_code_keeps_its_text_and_source_range() {
        let source = "```rust\nfn main() {\n    println!(\"hi\");\n}\n```\n";
        let blocks = map::blocks(source);
        let job = job(&blocks[0], 13.0, 19.5);
        assert_eq!(job.text, blocks[0].text());
        let first = job.sections.first().expect("a code section").format.color;
        assert!(job.sections.iter().any(|section| section.format.color != first));
        let run = source_run(&blocks[0]);
        assert_eq!(&source[run.source], job.text);
    }

    #[test]
    fn a_hit_on_a_highlighted_second_line_finds_its_source_byte() {
        let source = "```rust\nfn main() {\n    println!(\"hi\");\n}\n```\n";
        let blocks = map::blocks(source);
        let context = egui::Context::default();
        let mut body = None;
        crate::test_frame::run(&context, Default::default(), |ui| {
            body = Some(body_ui(ui, &blocks[0]));
        });
        let drawn = body.expect("a highlighted body");
        let character = blocks[0].text().find("println").expect("the macro");
        let cursor = drawn
            .galley
            .as_ref()
            .expect("a galley")
            .pos_from_cursor(egui::text::CCursor::new(character));
        let point = drawn.rect.min + cursor.center().to_vec2();
        let expected = source.find("println").expect("the source macro");
        assert_eq!(super::super::page::offset_at(source, &[drawn], point), Some(expected));
    }

    #[test]
    fn a_line_too_long_for_the_column_is_wrapped_inside_it() {
        let long = "let answer = some_function(alpha, beta, gamma, delta, epsilon, zeta);";
        let source = format!("```rust\n{long}\n```\n");
        let blocks = map::blocks(&source);
        let context = egui::Context::default();
        let mut drawn = None;
        crate::test_frame::run(&context, Default::default(), |ui| {
            drawn = Some(body(ui, &blocks[0], 0, egui::pos2(20.0, 30.0), 220.0, 13.0).0);
        });
        let drawn = drawn.expect("a wrapped body");
        let galley = drawn.galley.as_ref().expect("a galley");
        assert!(galley.rows.len() > 1, "the line should take more than one row");
        assert!(galley.size().x <= 221.0, "no row may run past the column");
        // The source keeps one line; only the page splits it.
        assert!(!blocks[0].text().trim_end().contains('\n'));
        assert_eq!(drawn.run.text, blocks[0].text());
    }

    fn body_ui(ui: &mut egui::Ui, block: &map::Block) -> Drawn {
        body(ui, block, 0, egui::pos2(20.0, 30.0), 400.0, 13.0).0
    }
}
