//! A picture's colour depth and colour space, read from the header like its size.
//!
//! "240 × 160 像素" says how much room a picture has; it does not say what is in each pixel. Two
//! files of the same size can be a 1-bit black-and-white scan and a 16-bit-per-channel
//! photograph, and a reader comparing them wants to know which is which without opening a
//! hex editor. Every format writes those two facts in a field next to the size, so this reads
//! them the same way `image_size` reads the size: from the head, without decoding anything.

use std::path::Path;

/// How much of the file is read: enough for a JPEG that puts its tables before the frame header.
const HEAD: usize = 128 * 1024;

/// The head of the file, or nothing when it cannot be read (an unreadable file is not a depth).
///
/// The size comes from the decoder, which answers in words a reader can compare; the depth is
/// the one thing a decoder will not say, because it converts every picture it opens into its own
/// pixel type: a 1-bit scan and a 16-bit photograph both leave a PNG decoder as eight-bit grey,
/// and a palette GIF leaves as RGB. So this still reads the field itself.
fn read_head(path: &Path) -> Option<Vec<u8>> {
    use std::io::Read;
    let file = std::fs::File::open(path).ok()?;
    let mut bytes = Vec::with_capacity(HEAD);
    file.take(HEAD as u64).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

/// What one pixel costs and what the channels mean, in the words a reader would use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Depth {
    /// Bits per channel: 1, 8 or 16 are what these formats actually write.
    pub(crate) bits: u8,
    /// The colour space, as the file's own header declares it.
    pub(crate) space: &'static str,
    /// Whether an alpha channel is present, so "透明" can be said only when it is true.
    pub(crate) alpha: bool,
}

impl Depth {
    /// The 位深 row on its own, for a reader who wants the number and nothing else.
    pub(crate) fn bits_said(&self) -> String {
        format!("{} 位", self.bits)
    }

    /// The 色彩空间 row on its own: what the channels mean, and whether there is an alpha one.
    pub(crate) fn space_said(&self) -> String {
        match self.alpha {
            true => format!("{} + 透明", self.space),
            false => self.space.to_owned(),
        }
    }
}

/// The depth of an image file, when its format is one this can read a depth from.
pub(crate) fn of_file(path: &Path) -> Option<Depth> {
    depth_of(&read_head(path)?)
}

/// The depth in the header, by format. `None` for a format this does not know, or a header that
/// stops before the field: a guess would be worse than saying nothing.
pub(crate) fn depth_of(bytes: &[u8]) -> Option<Depth> {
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

/// PNG: `IHDR` carries the bit depth and the colour type, and the type names the channels.
fn png(bytes: &[u8]) -> Option<Depth> {
    let bits = bytes.get(24).copied().filter(|bits| matches!(bits, 1 | 2 | 4 | 8 | 16))?;
    let (space, alpha) = match bytes.get(25)? {
        0 => ("灰度", false),
        2 => ("RGB", false),
        3 => ("索引色", false),
        4 => ("灰度", true),
        6 => ("RGB", true),
        _ => return None,
    };
    Some(Depth { bits, space, alpha })
}

/// GIF: a pixel is an index into a palette, so what one pixel costs is the width of that index.
fn gif(bytes: &[u8]) -> Option<Depth> {
    let packed = *bytes.get(10)?;
    // Bit 7 says a global colour table follows, and its size field is the log2 of its entries.
    // Without one, the colour resolution above the sorted flag is the only hint there is.
    let bits = match packed & 0x80 != 0 {
        true => (packed & 0b111) + 1,
        false => ((packed >> 4) & 0b111) + 1,
    };
    Some(Depth { bits, space: "索引色", alpha: false })
}

/// BMP: bits per pixel, and the compression field says whether the fourth channel is alpha.
fn bmp(bytes: &[u8]) -> Option<Depth> {
    let wide = u16::from_le_bytes([*bytes.get(28)?, *bytes.get(29)?]);
    let compression =
        u32::from_le_bytes([*bytes.get(30)?, *bytes.get(31)?, *bytes.get(32)?, *bytes.get(33)?]);
    // Per-channel bits: a 24-bit pixel is three channels of eight, a 16-bit one is five each.
    let per = match wide {
        32 | 24 => 8,
        16 => 5,
        other => other.min(8) as u8,
    };
    // Compression 3 is BI_BITFIELDS (an alpha mask is possible); 0 is plain RGB.
    let space = match wide {
        1 | 4 | 8 if compression == 0 => "索引色",
        _ => "RGB",
    };
    Some(Depth { bits: per, space, alpha: wide == 32 })
}

/// WebP: three layouts, each saying what its pixels are.
fn webp(bytes: &[u8]) -> Option<Depth> {
    match bytes.get(12..16)? {
        // Extended: the flags byte says whether an alpha chunk is there.
        b"VP8X" => {
            let flags = *bytes.get(20)?;
            Some(Depth { bits: 8, space: "RGB", alpha: flags & 0x10 != 0 })
        }
        // Lossy: 8-bit YUV, converted to RGB for drawing.
        b"VP8 " => Some(Depth { bits: 8, space: "YUV", alpha: false }),
        // Lossless: the 5-byte header after the signature packs the size and an alpha bit.
        b"VP8L" => {
            let mut bits = [0u8; 4];
            bits.copy_from_slice(bytes.get(21..25)?);
            Some(Depth { bits: 8, space: "RGB", alpha: u32::from_le_bytes(bits) >> 28 & 1 == 1 })
        }
        _ => None,
    }
}

/// JPEG: walk to the start-of-frame, which carries the precision and the component count.
fn jpeg(bytes: &[u8]) -> Option<Depth> {
    let mut at = 2;
    while at + 3 < bytes.len() {
        if bytes[at] != 0xFF {
            return None;
        }
        let marker = bytes[at + 1];
        if marker == 0xFF {
            at += 1;
            continue;
        }
        if (0xD0..=0xD9).contains(&marker) {
            at += 2;
            continue;
        }
        let length = usize::from(u16::from_be_bytes([*bytes.get(at + 2)?, *bytes.get(at + 3)?]));
        let frame = (0xC0..=0xCF).contains(&marker) && ![0xC4, 0xC8, 0xCC].contains(&marker);
        if frame {
            let bits = *bytes.get(at + 4)?;
            let (space, alpha) = match *bytes.get(at + 9)? {
                1 => ("灰度", false),
                3 => ("YCbCr", false),
                4 => ("CMYK", false),
                _ => return None,
            };
            return Some(Depth { bits, space, alpha });
        }
        at += 2 + length;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The two rows the facts column shows, said as one line, so a test can compare both at once.
    fn said(depth: Depth) -> String {
        format!("{} · {}", depth.bits_said(), depth.space_said())
    }

    /// A PNG header with the given depth and colour type, long enough for the fields read here.
    fn png_header(depth: u8, kind: u8) -> Vec<u8> {
        let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
        bytes.extend_from_slice(&[0, 0, 0, 13]);
        bytes.extend_from_slice(b"IHDR");
        bytes.extend_from_slice(&200u32.to_be_bytes());
        bytes.extend_from_slice(&120u32.to_be_bytes());
        bytes.extend_from_slice(&[depth, kind, 0, 0, 0]);
        bytes
    }

    #[test]
    fn a_png_says_its_depth_and_what_its_channels_mean() {
        assert_eq!(
            depth_of(&png_header(8, 2)),
            Some(Depth { bits: 8, space: "RGB", alpha: false })
        );
        let photo = depth_of(&png_header(8, 2)).expect("a header this test built");
        assert_eq!(photo.bits_said(), "8 位");
        assert_eq!(photo.space_said(), "RGB");
        let clear = depth_of(&png_header(16, 6)).expect("a header this test built");
        assert_eq!(clear.space_said(), "RGB + 透明", "alpha belongs to the space row");
        assert_eq!(clear.bits_said(), "16 位", "and not to the depth row");
        assert_eq!(said(clear), "16 位 · RGB + 透明");
        assert_eq!(depth_of(&png_header(1, 0)).map(said), Some("1 位 · 灰度".into()));
        assert_eq!(
            depth_of(&png_header(8, 3)).map(|depth| depth.space),
            Some("索引色"),
            "a palette png is an index, not a channel"
        );
    }

    #[test]
    fn a_colour_type_that_does_not_exist_is_not_a_guess() {
        assert_eq!(depth_of(&png_header(8, 7)), None);
        assert_eq!(depth_of(&png_header(3, 2)), None, "three bits is not a png depth");
    }

    #[test]
    fn a_gif_is_a_palette_index_not_a_colour() {
        let mut bytes = b"GIF89a".to_vec();
        bytes.extend_from_slice(&64u16.to_le_bytes());
        bytes.extend_from_slice(&32u16.to_le_bytes());
        bytes.extend_from_slice(&[0x70, 0, 0]);
        assert_eq!(depth_of(&bytes).map(said), Some("8 位 · 索引色".into()));
    }

    #[test]
    fn a_bmp_counts_the_bits_per_channel_and_never_the_whole_pixel() {
        let mut bytes = b"BM".to_vec();
        bytes.resize(28, 0);
        bytes.extend_from_slice(&24u16.to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());
        assert_eq!(depth_of(&bytes).map(said), Some("8 位 · RGB".into()));
    }

    #[test]
    fn a_webp_says_what_its_layout_holds() {
        let mut lossy = b"RIFF".to_vec();
        lossy.extend_from_slice(&20u32.to_le_bytes());
        lossy.extend_from_slice(b"WEBPVP8 ");
        assert_eq!(depth_of(&lossy).map(said), Some("8 位 · YUV".into()));
        let mut extended = b"RIFF".to_vec();
        extended.extend_from_slice(&20u32.to_le_bytes());
        extended.extend_from_slice(b"WEBPVP8X");
        extended.extend_from_slice(&10u32.to_le_bytes());
        extended.push(0x10);
        assert_eq!(depth_of(&extended).map(said), Some("8 位 · RGB + 透明".into()));
        // Lossless: 0x2f, then the size, an alpha bit and the version packed in 32 bits.
        let mut lossless = b"RIFF".to_vec();
        lossless.extend_from_slice(&20u32.to_le_bytes());
        lossless.extend_from_slice(b"WEBPVP8L");
        lossless.extend_from_slice(&10u32.to_le_bytes());
        lossless.push(0x2f);
        lossless.extend_from_slice(&0x1000_0000u32.to_le_bytes());
        assert_eq!(depth_of(&lossless).map(said), Some("8 位 · RGB + 透明".into()));
        lossless[21..25].copy_from_slice(&0u32.to_le_bytes());
        assert_eq!(
            depth_of(&lossless).map(said),
            Some("8 位 · RGB".into()),
            "no alpha bit, no alpha"
        );
    }

    #[test]
    fn a_jpeg_walks_to_its_frame_for_the_precision_and_the_components() {
        let mut bytes = vec![0xFF, 0xD8];
        bytes.extend_from_slice(&[0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00]);
        bytes.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x11, 0x08]);
        bytes.extend_from_slice(&480u16.to_be_bytes());
        bytes.extend_from_slice(&640u16.to_be_bytes());
        bytes.extend_from_slice(&[3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1]);
        assert_eq!(depth_of(&bytes).map(said), Some("8 位 · YCbCr".into()));
    }

    #[test]
    fn text_is_not_an_image_and_has_no_depth() {
        assert_eq!(depth_of(b"hello, world\n"), None);
        assert_eq!(depth_of(b""), None);
    }

    #[test]
    fn a_file_on_disk_is_read_through_its_head_like_its_size_is() {
        let path = std::env::temp_dir().join("just-open-depth-read.png");
        std::fs::write(&path, png_header(8, 6)).expect("a writable temp dir");
        let depth = of_file(&path).expect("a png header this test wrote");
        assert_eq!(depth.bits_said(), "8 位");
        assert_eq!(depth.space_said(), "RGB + 透明");
        let _ = std::fs::remove_file(&path);
        assert_eq!(of_file(&path), None, "a file that is gone has no depth");
    }

    #[test]
    fn a_header_that_stops_before_the_field_says_nothing() {
        assert_eq!(depth_of(b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0"), None);
        assert_eq!(depth_of(b"GIF89a"), None);
    }
}
