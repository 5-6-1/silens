//! The picture suffixes: one list, read by everything that has to know.
//!
//! It used to be told three times — `kind` called `.jpe` a binary picture while the image
//! configuration did not admit it, so a JPEG opened as a read-only text page of its own bytes.
//! A suffix belongs here only if the `image` crate is built with the decoder for it
//! (`Cargo.toml`, `image` features): a suffix here that cannot be decoded is a red triangle
//! instead of a picture. That is why AVIF, HEIC and ICNS are absent although they are pictures.

/// Every suffix the image configuration presents, in the order its picker lists them.
pub const SUFFIXES: &[&str] =
    &["png", "jpg", "jpeg", "jpe", "gif", "webp", "bmp", "ico", "tif", "tiff"];
