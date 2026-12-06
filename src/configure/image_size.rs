//! A picture's own size, read from the bytes of its header.
//!
//! The status strip says how big a file is; for a picture the reader also wants how big the
//! picture is (`736 B` alone does not tell a 200×120 icon from a scan). Decoding the whole image
//! to measure it would cost far more than the answer is worth, so this reads only the few bytes
//! each format puts its size in — the same fields every viewer shows before it draws anything.

use std::path::Path;

/// How much of the file is read: enough for a JPEG that puts its tables before the frame header.
const HEAD: usize = 128 * 1024;

/// The width and height of an image file, when its format is one this can read a size from.
pub(crate) fn of_file(path: &Path) -> Option<(u32, u32)> {
    let bytes = read_head(path)?;
    size_of(&bytes)
}

/// The head of the file, or nothing when it cannot be read (an unreadable file is not a size).
pub(crate) fn read_head(path: &Path) -> Option<Vec<u8>> {
    use std::io::Read;
    let file = std::fs::File::open(path).ok()?;
    let mut bytes = Vec::with_capacity(HEAD);
    file.take(HEAD as u64).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

/// The size in the header, by format.
pub(crate) fn size_of(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return png(bytes);
    }
    if bytes.starts_with(b"GIF8") {
        return gif(bytes);
    }
    if bytes.starts_with(b"BM") {
        return bmp(bytes);
    }
    if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        return webp(bytes);
    }
    if bytes.starts_with(&[0xFF, 0xD8]) {
        return jpeg(bytes);
    }
    None
}

fn be32(bytes: &[u8], at: usize) -> Option<u32> {
    let slice = bytes.get(at..at + 4)?;
    Some(u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn be16(bytes: &[u8], at: usize) -> Option<u16> {
    let slice = bytes.get(at..at + 2)?;
    Some(u16::from_be_bytes([slice[0], slice[1]]))
}

fn le16(bytes: &[u8], at: usize) -> Option<u16> {
    let slice = bytes.get(at..at + 2)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

fn le32(bytes: &[u8], at: usize) -> Option<u32> {
    let slice = bytes.get(at..at + 4)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

/// PNG: the `IHDR` chunk is always first, so the size is at a fixed offset.
fn png(bytes: &[u8]) -> Option<(u32, u32)> {
    Some((be32(bytes, 16)?, be32(bytes, 20)?))
}

/// GIF: the logical screen descriptor, little endian.
fn gif(bytes: &[u8]) -> Option<(u32, u32)> {
    Some((u32::from(le16(bytes, 6)?), u32::from(le16(bytes, 8)?)))
}

/// BMP: a signed height means the rows are stored bottom-up; the size is still the size.
fn bmp(bytes: &[u8]) -> Option<(u32, u32)> {
    let width = le32(bytes, 18)? as i32;
    let height = le32(bytes, 22)? as i32;
    Some((width.unsigned_abs(), height.unsigned_abs()))
}

/// WebP: three layouts, each with the size in a different place.
fn webp(bytes: &[u8]) -> Option<(u32, u32)> {
    match bytes.get(12..16) {
        // Extended format: 24-bit width-1 and height-1.
        Some(b"VP8X") => {
            let wide = bytes.get(24..27)?;
            let high = bytes.get(27..30)?;
            let width =
                1 + u32::from(wide[0]) + (u32::from(wide[1]) << 8) + (u32::from(wide[2]) << 16);
            let height =
                1 + u32::from(high[0]) + (u32::from(high[1]) << 8) + (u32::from(high[2]) << 16);
            Some((width, height))
        }
        // Lossy: the frame header's 14-bit dimensions after the start code.
        Some(b"VP8 ") => {
            (bytes.get(26..29)? == [0x9d, 0x01, 0x2a]).then_some(())?;
            let width = u32::from(le16(bytes, 29)? & 0x3fff);
            let height = u32::from(le16(bytes, 31)? & 0x3fff);
            Some((width, height))
        }
        // Lossless: 14 bits each, packed into one little-endian word.
        Some(b"VP8L") => {
            (bytes.get(20) == Some(&0x2f)).then_some(())?;
            let packed = le32(bytes, 21)?;
            Some(((packed & 0x3fff) + 1, ((packed >> 14) & 0x3fff) + 1))
        }
        _ => None,
    }
}

/// JPEG: walk the marker segments until a start-of-frame, which carries the size.
fn jpeg(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut at = 2;
    while at + 3 < bytes.len() {
        if bytes[at] != 0xFF {
            // Not a marker where one must be: the file is truncated or not a JPEG after all.
            return None;
        }
        let marker = bytes[at + 1];
        // Standalone markers (padding, restart) carry no length.
        if marker == 0xFF {
            at += 1;
            continue;
        }
        if (0xD0..=0xD9).contains(&marker) {
            at += 2;
            continue;
        }
        // JPEG writes its segment lengths and frame size big-endian, unlike every format above.
        let length = usize::from(be16(bytes, at + 2)?);
        // SOF0–SOF15, except the three markers in that range that are not frames.
        let frame = (0xC0..=0xCF).contains(&marker) && ![0xC4, 0xC8, 0xCC].contains(&marker);
        if frame {
            let height = u32::from(be16(bytes, at + 5)?);
            let width = u32::from(be16(bytes, at + 7)?);
            return Some((width, height));
        }
        at += 2 + length;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_png_reports_the_size_in_its_header() {
        let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
        bytes.extend_from_slice(&[0, 0, 0, 13]);
        bytes.extend_from_slice(b"IHDR");
        bytes.extend_from_slice(&200u32.to_be_bytes());
        bytes.extend_from_slice(&120u32.to_be_bytes());
        bytes.extend_from_slice(&[8, 2, 0, 0, 0]);
        assert_eq!(size_of(&bytes), Some((200, 120)));
    }

    #[test]
    fn a_gif_reads_its_screen_descriptor() {
        let mut bytes = b"GIF89a".to_vec();
        bytes.extend_from_slice(&64u16.to_le_bytes());
        bytes.extend_from_slice(&32u16.to_le_bytes());
        bytes.extend_from_slice(&[0; 4]);
        assert_eq!(size_of(&bytes), Some((64, 32)));
    }

    #[test]
    fn a_bmp_takes_the_absolute_height() {
        let mut bytes = b"BM".to_vec();
        bytes.resize(18, 0);
        bytes.extend_from_slice(&(-40i32).to_le_bytes());
        bytes.extend_from_slice(&(-30i32).to_le_bytes());
        assert_eq!(size_of(&bytes), Some((40, 30)));
    }

    #[test]
    fn a_jpeg_walks_to_its_frame_header() {
        // SOI, an APP0 segment that must be skipped, then SOF0 with 640×480.
        let mut bytes = vec![0xFF, 0xD8];
        bytes.extend_from_slice(&[0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00]);
        bytes.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x11, 0x08]);
        bytes.extend_from_slice(&480u16.to_be_bytes());
        bytes.extend_from_slice(&640u16.to_be_bytes());
        assert_eq!(size_of(&bytes), Some((640, 480)));
    }

    #[test]
    fn a_webp_extended_header_adds_one_to_each_side() {
        let mut bytes = b"RIFF".to_vec();
        bytes.extend_from_slice(&20u32.to_le_bytes());
        bytes.extend_from_slice(b"WEBPVP8X");
        bytes.extend_from_slice(&10u32.to_le_bytes());
        bytes.extend_from_slice(&[0, 0, 0, 0]); // flags + reserved
        bytes.extend_from_slice(&[199, 0, 0]); // width - 1
        bytes.extend_from_slice(&[119, 0, 0]); // height - 1
        assert_eq!(size_of(&bytes), Some((200, 120)));
    }

    #[test]
    fn text_is_not_an_image_and_has_no_size() {
        assert_eq!(size_of(b"hello, world\n"), None);
        assert_eq!(size_of(b""), None);
    }

    #[test]
    fn a_truncated_header_says_nothing_rather_than_guessing() {
        assert_eq!(size_of(b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0"), None);
    }
}
