//! The picture's side column: what a reader wants to know before deciding whether to look.
//!
//! Size, format and bytes were already there; these cases pin the two facts that say what is
//! actually in a pixel — the colour depth and the colour space — because two pictures of the same
//! size can be a 1-bit scan and a 16-bit photograph.

use egui::{Pos2, Rect, vec2};

use super::gui_markdown_tests::painted_texts;

/// A PNG header with the given depth and colour type, plus enough zero bytes to be a file.
fn png(depth: u8, kind: u8) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR".to_vec();
    bytes.extend_from_slice(&240u32.to_be_bytes());
    bytes.extend_from_slice(&160u32.to_be_bytes());
    bytes.extend_from_slice(&[depth, kind, 0, 0, 0]);
    bytes.resize(512, 0);
    bytes
}

/// The window, with the compare column on, run until the facts are on screen.
fn painted_facts(name: &str, bytes: Vec<u8>) -> Vec<String> {
    let dir = std::env::temp_dir().join("just-open-image-facts");
    std::fs::create_dir_all(&dir).expect("a place for the fixture");
    let path = dir.join(name);
    std::fs::write(&path, bytes).expect("the fixture");

    let mut app = crate::App::new();
    app.open(path);
    app.set_parameter("compare", 1.0);
    let ctx = egui::Context::default();
    let mut texts = Vec::new();
    for _ in 0..4 {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
            ..Default::default()
        };
        let output = crate::test_frame::run(&ctx, input, |ui| app.frame_body(ui));
        texts = painted_texts(&output);
    }
    texts
}

#[test]
fn an_eight_bit_png_says_so_in_its_column() {
    let texts = painted_facts("rgba.png", png(8, 6));
    assert!(texts.iter().any(|text| text == "位深"), "a 位深 row: {texts:?}");
    assert!(texts.iter().any(|text| text == "8 位"), "its value: {texts:?}");
    assert!(texts.iter().any(|text| text == "色彩空间"), "a 色彩空间 row: {texts:?}");
    assert!(texts.iter().any(|text| text == "RGB + 透明"), "an alpha png says so: {texts:?}");
}

#[test]
fn a_one_bit_scan_is_not_called_a_photograph() {
    let texts = painted_facts("scan.png", png(1, 0));
    assert!(texts.iter().any(|text| text == "1 位"), "its depth: {texts:?}");
    assert!(texts.iter().any(|text| text == "灰度"), "its space: {texts:?}");
    assert!(
        !texts.iter().any(|text| text == "RGB + 透明"),
        "no alpha is claimed where there is none: {texts:?}"
    );
}
