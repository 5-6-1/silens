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
    right: f32,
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
            right: text.pos.x + text.galley.size().x,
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

const SOURCE: &str = "- 狼人胜：杀光 2 名平民。\n- 好人胜：放逐全部 2 只狼。\n\n1. 狼人刀人：两只狼各自私信裁判。\n2. 预言家查验：私信裁判查 1 人。\n";

#[test]
fn a_bullet_and_a_number_end_at_the_same_edge() {
    let (runs, dots) = render(SOURCE);
    let dot = dots.first().unwrap_or_else(|| panic!("no bullet drawn: {:#?}", texts(&runs)));
    let dot_right = dot.centre + dot.radius;
    let number = runs
        .iter()
        .find(|run| {
            let body = run.text.trim_end_matches('.');
            !body.is_empty() && body.chars().all(|c| c.is_ascii_digit())
        })
        .unwrap_or_else(|| panic!("no ordered marker: {:#?}", texts(&runs)));
    let delta = (dot_right - number.right).abs();
    // Both boxes are the same width, so both markers must end where the box ends. Before the patch
    // the dot sat in the middle: about half a box to the left of the number's edge.
    assert!(
        delta < 1.5,
        "dot right={dot_right} number right={} differ by {delta}\n{:#?}",
        number.right,
        texts(&runs)
    );
}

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
