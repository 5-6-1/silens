//! The window's own size and position, remembered between runs.
//!
//! A reader who moves or widens the window once should not have to do it again next morning.
//! The first launch takes [`DEFAULT`]; later launches restore the last normal window. Geometry is
//! fitted to the current monitor on the first frame (see `viewport_watch::note`).
//!
//! Kept beside the settings (`%APPDATA%\silens\window.txt`) and not inside them: the settings
//! file is the reader's to edit, with their comments in it, and a program that rewrote it every
//! time a window moved would eat them.

use std::fs;

/// What a first launch asks for: a width a code review wants and a height a short file needs.
pub(crate) const DEFAULT: (f32, f32) = (1100.0, 720.0);

/// The window's last normal outer origin and inner size, in egui points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WindowState {
    pub size: [f32; 2],
    pub position: Option<[f32; 2]>,
}

fn path() -> Option<std::path::PathBuf> {
    let settings = crate::settings::path()?;
    Some(settings.with_file_name("window.txt"))
}

/// Parse saved geometry. Older files have only a size; half a position is ignored.
fn parse(text: &str) -> Option<WindowState> {
    let (mut width, mut height, mut x, mut y) = (None, None, None, None);
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let Ok(value) = value.trim().parse::<f32>() else {
            continue;
        };
        match key.trim() {
            "width" => width = Some(value),
            "height" => height = Some(value),
            "x" => x = Some(value),
            "y" => y = Some(value),
            _ => {}
        }
    }
    // A window cannot be zero or negative points wide; a half-written file must not open one.
    let (width, height) = (width?, height?);
    if !(width >= 320.0 && height >= 240.0 && width.is_finite() && height.is_finite()) {
        return None;
    }
    let position = x.zip(y).filter(|(x, y)| x.is_finite() && y.is_finite()).map(|(x, y)| [x, y]);
    Some(WindowState { size: [width, height], position })
}

/// The size and position last remembered, if they were ever written.
pub(crate) fn saved() -> Option<WindowState> {
    parse(&fs::read_to_string(path()?).ok()?)
}

/// Remember the normal size and outer origin for the next launch.
pub(crate) fn remember(size: (f32, f32), position: Option<(f32, f32)>) {
    let Some(path) = path() else {
        return;
    };
    let mut text = format!("width = {:.0}\nheight = {:.0}\n", size.0, size.1);
    if let Some((x, y)) = position {
        text.push_str(&format!("x = {:.0}\ny = {:.0}\n", x, y));
    }
    let _ = fs::write(path, text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_half_written_file_is_not_a_size() {
        assert!(parse("width = 1100\n").is_none(), "height is required");
        assert!(parse("width = 1100\nheight = 720\n").is_some());
    }

    #[test]
    fn an_outer_origin_survives_the_round_trip_but_is_optional() {
        let text = "width = 900\nheight = 600\nx = -120\ny = 48\n";
        let state = parse(text).expect("complete geometry");
        assert_eq!(state.size, [900.0, 600.0]);
        assert_eq!(state.position, Some([-120.0, 48.0]));
        let old = parse("width = 900\nheight = 600\n").expect("older files have no position");
        assert_eq!(old.position, None);
        let half = parse("width = 900\nheight = 600\nx = 20\n").expect("size is still usable");
        assert_eq!(half.position, None, "half a position is never guessed");
    }
}
