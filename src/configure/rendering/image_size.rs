//! A picture's own size, asked of its decoder instead of parsed by hand.
//!
//! The status strip says how big a file is; for a picture the reader also wants how big the
//! picture is (`736 B` alone does not tell a 200×120 icon from a scan). Decoding the pixels to
//! find out would cost far more than the answer is worth, so this asks the format's own decoder
//! for its dimensions: every codec `image` ships answers that from the header, before a single
//! pixel is read. That replaces a hand-written reader per format — five of them, each with its
//! own idea of where the numbers sit, and none of them able to say anything about a TIFF.
//! The values are the stored, un-rotated dimensions; a rotated JPEG can be drawn with width and
//! height swapped.

use std::path::Path;

/// The width and height of an image file, when its format is one this build can read.
pub(crate) fn of_file(path: &Path) -> Option<(u32, u32)> {
    let reader = ::image::ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    reader.into_dimensions().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A picture of the given size, written into `dir` under a name no other test shares: GIF
    /// and ICO write their own header, so the bytes are made by an encoder rather than by hand.
    fn written(dir: &std::path::Path, name: &str, format: ::image::ImageFormat) -> PathBuf {
        let picture = ::image::RgbImage::from_pixel(200, 120, ::image::Rgb([10, 20, 30]));
        let mut out = std::io::Cursor::new(Vec::new());
        ::image::DynamicImage::ImageRgb8(picture)
            .write_to(&mut out, format)
            .expect("the encoder this build ships writes it");
        let path = dir.join(name);
        std::fs::create_dir_all(dir).expect("a temporary directory");
        std::fs::write(&path, out.into_inner()).expect("the file is written");
        path
    }

    fn shape(format: ::image::ImageFormat, name: &str) -> Option<(u32, u32)> {
        let dir = std::env::temp_dir().join(format!("silens-image-size-{}", std::process::id()));
        let path = written(&dir, name, format);
        let size = of_file(&path);
        // Leaving a picture behind would be one more thing a later run has to explain.
        std::fs::remove_file(&path).ok();
        size
    }

    #[test]
    fn a_png_says_the_size_its_encoder_wrote() {
        assert_eq!(shape(::image::ImageFormat::Png, "a.png"), Some((200, 120)));
    }

    #[test]
    fn a_gif_says_the_size_of_its_screen() {
        assert_eq!(shape(::image::ImageFormat::Gif, "a.gif"), Some((200, 120)));
    }

    #[test]
    fn a_bmp_says_the_size_even_though_its_rows_are_stored_bottom_up() {
        assert_eq!(shape(::image::ImageFormat::Bmp, "a.bmp"), Some((200, 120)));
    }

    #[test]
    fn a_jpeg_walks_to_its_frame_header() {
        assert_eq!(shape(::image::ImageFormat::Jpeg, "a.jpg"), Some((200, 120)));
    }

    #[test]
    fn a_tiff_is_read_by_the_decoder_this_never_had_a_parser_for() {
        assert_eq!(shape(::image::ImageFormat::Tiff, "a.tiff"), Some((200, 120)));
    }

    #[test]
    fn a_file_that_is_not_a_picture_has_no_size() {
        let dir = std::env::temp_dir().join(format!("silens-image-size-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a temporary directory");
        let path = dir.join("words.txt");
        std::fs::write(&path, b"hello, world\n").expect("the file is written");
        assert_eq!(of_file(&path), None);
        std::fs::remove_file(&path).ok();
        assert_eq!(of_file(&dir.join("nothing-here.png")), None);
    }
}
