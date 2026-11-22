//! The page's painted inventory: a golden record of what it draws, shape by shape.
//!
//! The Markdown work has to leave the rendering exactly as it looked, with one registered change
//! (coloured code fences). A pixel comparison would fail on every font update and on every machine,
//! so the guard is looser and stricter at once: every text shape is recorded with its position, its
//! size, the family and size of every section, its colour and its words, and every rectangle with
//! its position, size and fill. That is what "the same page" means at the level this code decides
//! it — `markdown_page` chooses positions, faces and colours; it does not choose glyph bitmaps.
//!
//! Re-record with `JUST_OPEN_GOLDEN=1 cargo test --locked golden` and read the diff: any change
//! there is a change a reader could see.

use egui::{FontFamily, Shape};

/// One Markdown document that reaches every kind of block the page knows.
const FIXTURE: &str = "\
# Heading one

## Heading two

### Heading three

#### Heading four

##### Heading five

###### Heading six

plain **bold** *italic* ***both*** ~~gone~~ `code` [link](https://example.com)

- first
- second
  - nested

1. one
2. two

> quoted line

```rust
fn main() {}
```

| left | mid | right |
| :--- | :---: | ---: |
| a | **b** | 3 |

- [x] done
- [ ] todo

![alt](pic.png)

---
";

fn family_name(family: &FontFamily) -> String {
    match family {
        FontFamily::Proportional => "prop".to_string(),
        FontFamily::Monospace => "mono".to_string(),
        FontFamily::Name(name) => (*name).to_string(),
    }
}

fn text_line(pos: egui::Pos2, galley: &egui::Galley) -> String {
    let mut sections = String::new();
    for section in &galley.job.sections {
        let format = &section.format;
        let [r, g, b, a] = format.color.to_array();
        sections.push_str(&format!(
            "{}@{:.1}#{r:02x}{g:02x}{b:02x}{a:02x} ",
            family_name(&format.font_id.family),
            format.font_id.size
        ));
    }
    format!(
        "T {:>7.1},{:>7.1} {:>7.1}x{:>5.1} [{sections}] {:?}",
        pos.x,
        pos.y,
        galley.size().x,
        galley.size().y,
        galley.text()
    )
}

fn rect_line(rect: egui::Rect, fill: egui::Color32, radius: f32) -> String {
    let [r, g, b, a] = fill.to_array();
    format!(
        "R {:>7.1},{:>7.1} {:>7.1}x{:>5.1} #{r:02x}{g:02x}{b:02x}{a:02x} r{radius:.1}",
        rect.min.x,
        rect.min.y,
        rect.width(),
        rect.height()
    )
}

fn walk(shape: &Shape, out: &mut Vec<String>) {
    match shape {
        Shape::Vec(items) => {
            for item in items {
                walk(item, out);
            }
        }
        Shape::Text(text) => out.push(text_line(text.pos, &text.galley)),
        Shape::Rect(rect) => {
            out.push(rect_line(rect.rect, rect.fill, f32::from(rect.corner_radius.nw)));
        }
        other => out.push(format!("O {}", kind_of(other))),
    }
}

fn kind_of(shape: &Shape) -> &'static str {
    match shape {
        Shape::Noop => "noop",
        Shape::Band(_) => "band",
        Shape::Circle(_) => "circle",
        Shape::Ellipse(_) => "ellipse",
        Shape::LineSegment { .. } => "segment",
        Shape::Path(_) => "path",
        Shape::Mesh(_) => "mesh",
        Shape::QuadraticBezier(_) => "quadratic",
        Shape::CubicBezier(_) => "cubic",
        Shape::Callback(_) => "callback",
        Shape::Vec(_) => "vec",
        Shape::Text(_) => "text",
        Shape::Rect(_) => "rect",
    }
}

/// Draw the fixture and return one line per painted shape, in paint order.
fn inventory() -> Vec<String> {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 4000.0))),
        ..Default::default()
    };
    let out = crate::test_frame::run(&ctx, input, |ui| {
        // Two passes: egui lays a nested `vertical` out on the frame it is opened, but the fixture's
        // first pass has no fonts and would record an empty page.
        super::page(ui, FIXTURE, 14.0, crate::theme::active(), None);
    });
    let mut lines = Vec::new();
    for clipped in &out.shapes {
        walk(&clipped.shape, &mut lines);
    }
    lines
}

fn path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/configure/markdown_golden_baseline.txt")
}

fn first_difference(baseline: &[&str], drawn: &[String]) -> String {
    for (index, line) in drawn.iter().enumerate() {
        match baseline.get(index) {
            Some(want) if want == line => {}
            Some(want) => {
                return format!("line {}:\n  baseline: {want}\n  drawn:    {line}", index + 1);
            }
            None => {
                return format!("line {}: the baseline ends, the page does not: {line}", index + 1);
            }
        }
    }
    format!("the page stops after {} shapes, the baseline has {}", drawn.len(), baseline.len())
}

#[test]
fn the_page_keeps_its_painted_inventory() {
    let drawn = inventory();
    let drawn = drawn.join("\n") + "\n";
    if std::env::var_os("JUST_OPEN_GOLDEN").is_some() {
        std::fs::write(path(), &drawn).expect("the baseline has to be writable");
    }
    // The fixture must reach every kind of block, or the golden page would stop covering the thing
    // it exists to protect.
    let texts = drawn.lines().filter(|line| line.starts_with("T ")).count();
    let rects = drawn.lines().filter(|line| line.starts_with("R ")).count();
    assert!(texts >= 20, "the fixture should paint many text shapes, painted {texts}");
    assert!(
        rects >= 5,
        "the fixture should paint the quote bar and the table chips, painted {rects}"
    );
    let baseline = std::fs::read_to_string(path()).unwrap_or_default();
    if baseline == drawn {
        return;
    }
    let baseline: Vec<&str> = baseline.lines().collect();
    let lines: Vec<String> = drawn.lines().map(str::to_owned).collect();
    panic!(
        "the page draws something else now; re-record with JUST_OPEN_GOLDEN=1 only when the \
         change is intended:\n{}",
        first_difference(&baseline, &lines)
    );
}
