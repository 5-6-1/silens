//! The geometry dump: one render of the reference sheet, every drawn element listed.
//!
//! The audit the visual work is driven by — numbers instead of screenshots. It walks the
//! paint list directly, so it needs none of the layout-test helpers and lives on its own.

use egui::Shape;
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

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
        let output = crate::test_frame::run(&context, input, |ui| {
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
