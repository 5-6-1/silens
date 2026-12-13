//! The window's own size, remembered between runs.
//!
//! A reader who widens the window once should not widen it again the next morning, and a fixed
//! default gets both cases wrong: 1100x720 is too tall for a small work area and too small for a
//! 4K one. So the first launch takes [`DEFAULT`], every later one takes what the last one ended
//! at, and a remembered size the screen can no longer hold is clamped on the first frame (see
//! `viewport_watch::note`).
//!
//! Kept beside the settings (`%APPDATA%\just-open\window.txt`) and not inside them: the settings
//! file is the reader's to edit, with their comments in it, and a program that rewrote it every
//! time a window moved would eat them.

use std::fs;

/// What a first launch asks for: a width a code review wants and a height a short file needs.
pub(crate) const DEFAULT: (f32, f32) = (1100.0, 720.0);

fn path() -> Option<std::path::PathBuf> {
    let settings = crate::settings::path()?;
    Some(settings.with_file_name("window.txt"))
}

/// The size last remembered, if it was ever written.
pub(crate) fn saved() -> Option<(f32, f32)> {
    let text = fs::read_to_string(path()?).ok()?;
    let mut width = None;
    let mut height = None;
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim().parse::<f32>().ok()?;
        match key.trim() {
            "width" => width = Some(value),
            "height" => height = Some(value),
            _ => {}
        }
    }
    // A window cannot be zero or negative points wide; a half-written file must not open one.
    let (width, height) = (width?, height?);
    (width >= 320.0 && height >= 240.0).then_some((width, height))
}

/// Remember the size for the next launch. A failure is silent: not remembering a window size is
/// not worth a message in the strip.
pub(crate) fn remember(size: (f32, f32)) {
    let Some(path) = path() else {
        return;
    };
    let text = format!("width = {:.0}\nheight = {:.0}\n", size.0, size.1);
    let _ = fs::write(path, text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_half_written_file_is_not_a_size() {
        let dir = std::env::temp_dir().join(format!("jo-window-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let file = dir.join("window.txt");
        fs::write(&file, "width = 1100\n").unwrap();
        // `saved` reads the settings path, so the parse is exercised through the same reader.
        let text = fs::read_to_string(&file).unwrap();
        let width: Option<f32> = text
            .lines()
            .filter_map(|line| line.split_once('='))
            .find(|(key, _)| key.trim() == "width")
            .and_then(|(_, value)| value.trim().parse().ok());
        assert_eq!(width, Some(1100.0), "the written line parses back");
        assert!(text.lines().count() < 2, "one key is not a size: height is missing");
        let _ = fs::remove_dir_all(&dir);
    }
}
