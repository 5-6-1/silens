use egui::load::BytesLoader;

use super::DataImages;

fn load(uri: &str) -> egui::load::BytesLoadResult {
    DataImages.load(&egui::Context::default(), uri)
}

fn bytes(uri: &str) -> Vec<u8> {
    match load(uri).expect("a data address the page can read") {
        egui::load::BytesPoll::Ready { bytes, .. } => bytes.to_vec(),
        egui::load::BytesPoll::Pending { .. } => panic!("a data address is ready at once"),
    }
}

#[test]
fn a_base64_picture_comes_back_as_its_bytes() {
    // The three bytes "abc" are the classic "YWJj"; a wrapped run holds the same picture.
    assert_eq!(bytes("data:image/png;base64,YWJj"), b"abc");
    assert_eq!(bytes("data:image/png;base64,YmFz\nZTY0"), b"base64");
    assert_eq!(bytes("data:text/plain;base64,YQ=="), b"a");
}

#[test]
fn the_mime_type_travels_with_the_bytes() {
    match load("data:image/png;base64,YWJj").expect("readable") {
        egui::load::BytesPoll::Ready { mime, .. } => assert_eq!(mime.as_deref(), Some("image/png")),
        egui::load::BytesPoll::Pending { .. } => panic!("a data address is ready at once"),
    }
}

#[test]
fn a_plain_data_address_is_the_bytes_after_the_comma() {
    assert_eq!(bytes("data:text/plain,hello"), b"hello");
}

#[test]
fn anything_that_is_not_a_data_address_is_left_to_other_loaders() {
    assert!(matches!(load("file:///tmp/pic.png"), Err(egui::load::LoadError::NotSupported)));
    assert!(matches!(load("data:image/png"), Err(egui::load::LoadError::Loading(_))));
    assert!(matches!(load("data:image/png;base64,$$$$"), Err(egui::load::LoadError::Loading(_))));
}
