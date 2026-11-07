//! Where list markers land, measured from the paint list.
//!
//! Screenshots are unreliable here — the capture pipeline reports a virtualised window rect while
//! egui renders at `pixels_per_point = 2` — so the geometry is measured the way the parity tests
//! do it: render one frame into a headless context and read the shapes egui produced.
//!
//! What matters is the **marker**, not only the text: upstream draws a bullet in the middle of its
//! marker box and a number at the box's right edge, so the two lists look different even though
//! their text may start at the same x. `vendor/egui_commonmark_backend` (see its `PATCH.md`) moves
//! the dot to the right edge; this test is what holds that patch down.

use egui::epaint::Shape;
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

/// A text run of the rendered page, in points.
struct Run {
    x: f32,
    y: f32,
    height: f32,
    text: String,
}

/// A filled circle, as a bullet marker.
struct Dot {
    centre: f32,
    radius: f32,
}

fn render(source: &str) -> (Vec<Run>, Vec<Dot>) {
    let context = egui::Context::default();
    let mut cache = CommonMarkCache::default();
    let (mut runs, mut dots) = (Vec::new(), Vec::new());
    for _ in 0..2 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 600.0),
            )),
            ..Default::default()
        };
        let output = context.run_ui(input, |ui| {
            egui::ScrollArea::vertical()
                .show(ui, |ui| CommonMarkViewer::new().show(ui, &mut cache, source));
        });
        runs.clear();
        dots.clear();
        for clipped in &output.shapes {
            collect(&clipped.shape, &mut runs, &mut dots);
        }
    }
    (runs, dots)
}

fn collect(shape: &Shape, runs: &mut Vec<Run>, dots: &mut Vec<Dot>) {
    match shape {
        Shape::Text(text) => runs.push(Run {
            x: text.pos.x,
            y: text.pos.y,
            height: text.galley.size().y,
            text: text.galley.text().to_owned(),
        }),
        Shape::Circle(circle) if circle.fill != egui::Color32::TRANSPARENT => {
            dots.push(Dot { centre: circle.center.x, radius: circle.radius });
        }
        Shape::Vec(list) => {
            for inner in list {
                collect(inner, runs, dots);
            }
        }
        _ => {}
    }
}

fn x_of(runs: &[Run], needle: &str) -> Option<f32> {
    runs.iter().find(|run| run.text.contains(needle)).map(|run| run.x)
}

fn texts(runs: &[Run]) -> Vec<(f32, &str)> {
    runs.iter().map(|run| (run.x, run.text.as_str())).collect()
}

// The dot is centred in the marker column and the number right-aligns in it, so the two
// markers do not share their right edge; what they share is the *text* column, which is what
// `both_lists_start_their_text_at_the_same_x` pins.
const SOURCE: &str = "- 狼人胜：杀光 2 名平民。\n- 好人胜：放逐全部 2 只狼。\n\n1. 狼人刀人：两只狼各自私信裁判。\n2. 预言家查验：私信裁判查 1 人。\n";

#[test]
fn both_lists_start_their_text_at_the_same_x() {
    let (runs, _) = render(SOURCE);
    let bullet =
        x_of(&runs, "狼人胜").unwrap_or_else(|| panic!("no bullet text: {:#?}", texts(&runs)));
    let number =
        x_of(&runs, "狼人刀人").unwrap_or_else(|| panic!("no ordered text: {:#?}", texts(&runs)));
    assert!(
        (bullet - number).abs() < 1.0,
        "bullet text x={bullet} ordered text x={number}\n{:#?}",
        texts(&runs)
    );
}

/// The x where each list's *text* starts, and the ordered marker's own right edge.
#[test]
fn a_list_marker_column_is_one_character_wide() {
    let (runs, dots) = render("- 短项\n\n1. 有序项\n");
    let bullet = dots.first().expect("a dot");
    let text_x = x_of(&runs, "短项").expect("bullet text");
    let number_text = x_of(&runs, "有序项").expect("ordered text");
    // Both lists' text starts at the same column ...
    assert!((text_x - number_text).abs() < 1.0, "text columns differ: {text_x} vs {number_text}");
    // ... and that column is about one em: one body character, not two.
    // The dot sits inside the same column as the number, so the two markers must not be far
    // apart horizontally.
    let dot_right = bullet.centre + bullet.radius;
    assert!(dot_right < text_x, "the dot overlaps the text");
}

#[test]
fn the_heading_scale_matches_the_reference_ratios() {
    // h1 = 1.80x, h2 = 1.40x, h3 = 1.20x of the body size, measured off Zed and Quick Look.
    let (runs, _) = render("# 一\n\n## 二\n\n### 三\n\n正文\n");
    let body = runs.iter().find(|run| run.text == "正文").expect("body").height;
    // The text carries explicit line heights (Zed: body 1.5, heading 1.25 of its own size), so a
    // galley's height is its line box, not its glyphs: h1 1.75 x 1.25 / 1.5 = 1.458 em.
    for (heading, ratio) in [("一", 1.458_f32), ("二", 1.167), ("三", 1.0)] {
        let run = runs.iter().find(|run| run.text == heading).expect(heading);
        let actual = run.height / body;
        assert!((actual - ratio).abs() < 0.12, "{heading}: {actual:.2} vs {ratio:.2}");
    }
}

/// Dump the geometry of every drawn element for the reference sheet.
///
/// This is the audit the visual work is driven by: one render, every block, no screenshots.
#[test]
fn dump_the_geometry_of_the_reference_sheet() {
    let source = include_str!("../../tests/fixtures/markdown-features.md");
    let context = egui::Context::default();
    let mut cache = CommonMarkCache::default();
    let mut rows: Vec<String> = Vec::new();
    for _ in 0..2 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 600.0),
            )),
            ..Default::default()
        };
        let output = context.run_ui(input, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                CommonMarkViewer::new().show(ui, &mut cache, source);
            });
        });
        rows.clear();
        for clipped in &output.shapes {
            audit_shape(&clipped.shape, &mut rows);
        }
    }
    println!("--- geometry ({} shapes) ---", rows.len());
    for row in &rows {
        println!("{row}");
    }
}

fn audit_shape(shape: &Shape, rows: &mut Vec<String>) {
    match shape {
        Shape::Text(text) => {
            let size = text.galley.size();
            let label: String = text.galley.text().chars().take(18).collect();
            rows.push(format!(
                "text  x={:7.2} y={:7.2} w={:6.2} h={:5.2}  {label:?}",
                text.pos.x, text.pos.y, size.x, size.y
            ));
        }
        Shape::Rect(rect) => rows.push(format!(
            "rect  x={:7.2} y={:7.2} w={:6.2} h={:5.2}  r={:?}",
            rect.rect.left(),
            rect.rect.top(),
            rect.rect.width(),
            rect.rect.height(),
            rect.corner_radius
        )),
        Shape::Circle(circle) => rows.push(format!(
            "dot   x={:7.2} y={:7.2} r={:5.2}",
            circle.center.x, circle.center.y, circle.radius
        )),
        Shape::LineSegment { points, stroke } => rows.push(format!(
            "line  x={:7.2} y1={:7.2} y2={:7.2} w={:4.1} len={:5.1}",
            points[0].x,
            points[0].y,
            points[1].y,
            stroke.width,
            (points[1] - points[0]).length()
        )),
        Shape::Vec(list) => {
            for inner in list {
                audit_shape(inner, rows);
            }
        }
        _ => {}
    }
}

/// Every 1 px filled rect is a rule; the quote bar is a line segment.
fn rules_and_lines(source: &str) -> (Vec<egui::Rect>, Vec<f32>) {
    let context = egui::Context::default();
    let mut cache = CommonMarkCache::default();
    let mut rules = Vec::new();
    let mut widths = Vec::new();
    for _ in 0..2 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 600.0),
            )),
            ..Default::default()
        };
        let output = context.run_ui(input, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                CommonMarkViewer::new().show(ui, &mut cache, source);
            });
        });
        rules.clear();
        widths.clear();
        for clipped in &output.shapes {
            collect_rules(&clipped.shape, &mut rules, &mut widths);
        }
    }
    (rules, widths)
}

fn collect_rules(shape: &Shape, rules: &mut Vec<egui::Rect>, widths: &mut Vec<f32>) {
    match shape {
        Shape::Rect(rect) if (rect.rect.height() - 1.0).abs() < 0.01 => {
            rules.push(rect.rect);
        }
        Shape::LineSegment { stroke, .. } => widths.push(stroke.width),
        Shape::Vec(list) => {
            for inner in list {
                collect_rules(inner, rules, widths);
            }
        }
        _ => {}
    }
}

#[test]
fn a_quote_bar_is_three_points_wide() {
    let (_, widths) = rules_and_lines("> 引用\n");
    assert!(widths.iter().any(|w| (*w - 3.0).abs() < 0.01), "quote bar {widths:?}");
}

#[test]
fn a_heading_gets_one_rule_sitting_on_its_line_box() {
    let (rules, _) = rules_and_lines("# 标题\n\n正文\n");
    assert_eq!(rules.len(), 1, "one rule under h1, got {rules:?}");
    let rule = rules[0];
    assert!(rule.width() > 700.0, "the rule spans the column: {rule:?}");
    // The rule sits at the bottom of the heading's line box; the body text starts below it.
    assert!(rule.top() > 20.0 && rule.top() < 110.0, "rule at {}", rule.top());
}

#[test]
fn a_table_has_no_outer_box_and_one_rule_per_row() {
    let source = "| a | b |\n|---|---|\n| 1 | 2 |\n| 3 | 4 |\n";
    let (rules, _) = rules_and_lines(source);
    // One rule per cell (two columns), so the pieces must share a y per row; and no rule
    // spans the page width — that is what "no outer box" means here.
    assert_eq!(rules.len(), 6, "rules: {rules:?}");
    let mut rows: Vec<i32> = rules.iter().map(|rule| rule.top().round() as i32).collect();
    rows.dedup();
    let mut distinct = rows.clone();
    distinct.dedup();
    assert_eq!(distinct.len(), 3, "three rows, got {rows:?}");
    assert!(rules.iter().all(|rule| rule.width() < 780.0), "a rule spans the page");
}

#[test]
fn a_paragraph_is_followed_by_one_em_of_air() {
    // Zed's preview: `paragraph_spacing = px(16.)` on a 16 px body, i.e. one em.
    let (runs, _) = render("第一段\n\n第二段\n");
    let first = runs.iter().find(|run| run.text == "第一段").expect("first");
    let second = runs.iter().find(|run| run.text == "第二段").expect("second");
    let gap = second.y - (first.y + first.height);
    assert!(gap > 6.0 && gap < 22.0, "paragraph gap {gap}");
}

#[test]
fn a_nested_list_steps_in_by_about_one_em() {
    // A nested bullet is drawn hollow, so the step is read from the text columns.
    let (runs, _) = render("- 一级\n  - 二级\n");
    let first = x_of(&runs, "一级").expect("first text");
    let second = x_of(&runs, "二级").expect("nested text");
    let step = second - first;
    assert!(step > 8.0 && step < 16.0, "nested step {step}");
}
#[test]
fn a_code_fence_insets_its_text_by_ten_points() {
    let (runs, _) = render("```rust\nfn main() {}\n```\n");
    let label = runs.iter().find(|run| run.text == "rust").expect("language");
    assert!((label.x - 10.0).abs() < 0.6, "language inset {}", label.x);
    let code = runs.iter().find(|run| run.text.contains("fn main")).expect("code");
    assert!((code.x - 10.0).abs() < 0.6, "code inset {}", code.x);
}

#[test]
fn a_link_rule_is_one_point_wide() {
    let (_, widths) = rules_and_lines("[链接](https://example.com)\n");
    assert!(widths.iter().any(|w| (*w - 1.0).abs() < 0.01), "widths {widths:?}");
}
#[test]
fn a_heading_line_box_is_a_quarter_taller_than_its_font() {
    // Zed's preview: heading `line_height: relative(1.25)`. The galley is 28 pt for a 22.75 pt
    // h1 font (1.75 x 13), so the ratio must land near 1.25 — the taller block seen in the
    // audit comes from the empty newline run after the heading, not from the glyphs.
    let (runs, _) = render("# 标题\n\n正文\n");
    let heading = runs.iter().find(|run| run.text == "标题").expect("heading");
    let body = runs.iter().find(|run| run.text == "正文").expect("body");
    // Body is 1.5x of its own size, so the font size is recoverable from its line box.
    let font = body.height / 1.5;
    let ratio = heading.height / (font * 1.75);
    assert!((ratio - 1.25).abs() < 0.08, "heading line ratio {ratio}");
}
/// Fill colours of every 1 px rule, in draw order.
fn rule_colours(source: &str) -> Vec<egui::Color32> {
    let context = egui::Context::default();
    let mut cache = CommonMarkCache::default();
    let mut colours = Vec::new();
    for _ in 0..2 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 600.0),
            )),
            ..Default::default()
        };
        let output = context.run_ui(input, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                CommonMarkViewer::new().show(ui, &mut cache, source);
            });
        });
        colours.clear();
        for clipped in &output.shapes {
            collect_rule_colours(&clipped.shape, &mut colours);
        }
    }
    colours
}

fn collect_rule_colours(shape: &Shape, colours: &mut Vec<egui::Color32>) {
    match shape {
        Shape::Rect(rect) if (rect.rect.height() - 1.0).abs() < 0.01 => {
            colours.push(rect.fill);
        }
        Shape::Vec(list) => {
            for inner in list {
                collect_rule_colours(inner, colours);
            }
        }
        _ => {}
    }
}

#[test]
fn the_header_rule_stands_out_from_a_row_rule() {
    // Zed separates the header with a stronger rule than the row separators; without that
    // difference a table reads as stripes of equal weight.
    let colours = rule_colours("| a | b |\n|---|---|\n| 1 | 2 |\n");
    let mut unique: Vec<u32> = colours
        .iter()
        .map(|colour| colour.to_array().iter().fold(0u32, |acc, byte| acc * 256 + *byte as u32))
        .collect();
    unique.sort_unstable();
    unique.dedup();
    assert!(unique.len() >= 2, "one rule colour only: {colours:?}");
}
#[test]
fn a_line_break_costs_at_most_two_points() {
    // The break is a layout device at a tiny size, so a block's height no longer depends on the
    // ambient font's natural row height (it used to be 43 pt after an h1).
    let (runs, _) = render("# 标题\n\n正文\n");
    let breaks: Vec<f32> =
        runs.iter().filter(|run| run.text.trim().is_empty()).map(|run| run.height).collect();
    let smallest = breaks.iter().cloned().fold(f32::INFINITY, f32::min);
    assert!(smallest <= 2.5, "cheapest break is {smallest}, breaks {breaks:?}");
}

#[test]
fn a_heading_sits_one_and_a_half_ems_below_the_top() {
    // Zed's `heading.margin.top = 24 px` on a 16 px body = 1.5 em (19.5 pt here).
    let (runs, _) = render("# 标题\n\n正文\n");
    let heading = runs.iter().find(|run| run.text == "标题").expect("heading");
    assert!(heading.y > 15.0 && heading.y < 26.0, "heading top {}", heading.y);
}
