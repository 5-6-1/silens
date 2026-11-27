//! Pictures written into the document itself, as `data:` addresses.
//!
//! `![pic](data:image/png;base64,…)` carries its own bytes, so nothing is fetched and nothing is
//! read from disk. The rendering library used to bring a loader for these; the page draws its
//! own pictures now, so it brings this one instead.

use egui::load::{BytesLoadResult, BytesLoader, BytesPoll, LoadError};

/// The loader that answers `data:` addresses.
#[derive(Default)]
pub(crate) struct DataImages;

impl BytesLoader for DataImages {
    fn id(&self) -> &str {
        "just-open:data"
    }

    fn load(&self, _ctx: &egui::Context, uri: &str) -> BytesLoadResult {
        let rest = uri.strip_prefix("data:").ok_or(LoadError::NotSupported)?;
        let (meta, payload) = rest.split_once(',').ok_or_else(|| {
            LoadError::Loading("a data address is a mime type, a comma and the bytes".to_owned())
        })?;
        let (mime, bytes) = match meta.strip_suffix(";base64") {
            Some(mime) => (
                mime,
                decode(payload).ok_or_else(|| {
                    LoadError::Loading(
                        "a data address holds something that is not base64".to_owned(),
                    )
                })?,
            ),
            None => (meta, payload.as_bytes().to_vec()),
        };
        let mime = match mime.is_empty() {
            true => None,
            false => Some(mime.to_owned()),
        };
        Ok(BytesPoll::Ready { size: None, bytes: bytes.into(), mime })
    }

    fn forget(&self, _uri: &str) {}

    fn forget_all(&self) {}

    fn byte_size(&self) -> usize {
        0
    }
}

/// The value of one base64 digit, or `None` for anything outside the alphabet.
fn digit(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

/// The bytes a base64 run stands for, or `None` if it is not one.
///
/// Padding is optional at the end and whitespace is skipped, because a data address that was
/// wrapped across lines still holds the same picture.
fn decode(run: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(run.len() / 4 * 3);
    let mut bits = 0u32;
    let mut held = 0u32;
    for byte in run.bytes() {
        match byte {
            b'=' => break,
            b' ' | b'\n' | b'\r' | b'\t' => continue,
            byte => {
                held = held.wrapping_shl(6) | u32::from(digit(byte)?);
                bits += 6;
                if bits >= 8 {
                    bits -= 8;
                    out.push((held >> bits) as u8);
                    held &= (1 << bits) - 1;
                }
            }
        }
    }
    Some(out)
}

#[cfg(test)]
#[path = "data_images_tests.rs"]
mod tests;
