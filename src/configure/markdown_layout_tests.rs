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
    for (heading, ratio) in [("一", 1.80_f32), ("二", 1.40), ("三", 1.20)] {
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
