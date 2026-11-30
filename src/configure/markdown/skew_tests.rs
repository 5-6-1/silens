use super::*;

fn run(text: &str, style: map::Style) -> map::Run {
    map::Run { text: text.to_owned(), source: 0..0, style, url: None, picture: None }
}

#[test]
fn chinese_italic_asks_for_the_drawn_slant() {
    assert!(needs(&run("斜体", map::Style::Italic)));
    assert!(needs(&run("粗斜体", map::Style::BoldItalic)));
}

#[test]
fn a_latin_italic_keeps_its_own_face() {
    assert!(!needs(&run("italic", map::Style::Italic)));
}

#[test]
fn an_upright_run_is_never_slanted() {
    assert!(!needs(&run("斜体", map::Style::Plain)));
    assert!(!needs(&run("斜体", map::Style::Bold)));
}

#[test]
fn the_top_of_a_glyph_leans_right_and_the_baseline_stays() {
    let baseline = 100.0;
    let on = slant(egui::pos2(10.0, baseline), baseline);
    assert_eq!(on, egui::pos2(10.0, baseline));
    let top = slant(egui::pos2(10.0, baseline - 10.0), baseline);
    let want = 10.0 + 10.0 * SLANT;
    assert!((top.x - want).abs() < 0.01, "the top moved: {top:?}");
    assert_eq!(top.y, baseline - 10.0, "only the x moves");
}

#[test]
fn a_lower_half_does_not_lean_left() {
    let baseline = 100.0;
    let below = slant(egui::pos2(10.0, baseline + 4.0), baseline);
    assert_eq!(below.x, 10.0, "a descender keeps its place");
}
