use super::*;

#[test]
fn a_drawing_taller_than_the_painter_accepts_is_shrunk_to_fit() {
    let path = std::env::temp_dir().join("just-open-svg-tall.svg");
    let mut text = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"300\" height=\"6000\">\
         <rect x=\"0\" y=\"0\" width=\"300\" height=\"6000\"/></svg>",
    );
    text.push('\n');
    std::fs::write(&path, text).expect("the fixture");
    let (image, drawn, own) = rasterize(&path, 800.0, 2.0, 2048.0).expect("a drawing that fits");
    let _ = std::fs::remove_file(&path);
    assert!(image.width() <= 2048 && image.height() <= 2048, "both sides fit: {image:?}");
    // It is still a picture of the whole file, just a smaller one.
    let scale = own.x / 300.0;
    assert!((drawn.x / drawn.y - 300.0 / 6000.0).abs() < 0.01, "the shape is kept: {drawn:?}");
    assert!((own.x - 300.0 * scale).abs() < 0.01);
}

#[test]
fn the_raster_width_follows_the_view_and_the_zoom() {
    assert!((target_width(800.0, 1.0) - 800.0).abs() < 1e-4);
    assert!((target_width(800.0, 2.0) - 1600.0).abs() < 1e-4);
    // A collapsed panel still asks for something a rasteriser can produce.
    assert!((target_width(4.0, 0.25) - 32.0).abs() < 1e-4, "floor of 32 points");
}

fn path() -> std::path::PathBuf {
    std::path::PathBuf::from("D:/art/logo.svg")
}

#[test]
fn a_zoom_change_produces_a_different_raster() {
    let base = cache_key(&path(), None, 800.0, 1.0);
    assert_eq!(base, cache_key(&path(), None, 800.0, 1.0));
    assert_ne!(base, cache_key(&path(), None, 1600.0, 1.0));
}

#[test]
fn the_dpi_and_the_file_are_part_of_the_key() {
    let base = cache_key(&path(), None, 800.0, 1.0);
    assert_ne!(base, cache_key(&path(), None, 800.0, 2.0));
    assert_ne!(base, cache_key(std::path::Path::new("D:/art/other.svg"), None, 800.0, 1.0));
}

#[test]
fn a_new_mtime_invalidates_the_raster() {
    let now = std::time::SystemTime::now();
    let later = now + std::time::Duration::from_secs(30);
    assert_ne!(
        cache_key(&path(), Some(now), 800.0, 1.0),
        cache_key(&path(), Some(later), 800.0, 1.0)
    );
}
