//! Theme packs, and the palette currently in force.
//!
//! A pack is a small `key = value` file in a `themes` folder beside `settings.conf`: colour
//! overrides laid over the built-in palette, so a pack can change a few colours without
//! describing every one of them. The folder is read when the 主题 menu asks for names, so a
//! file dropped in while the window is open shows up without a relaunch; a name that is not
//! there falls back to the built-in palette rather than to no colours at all.
//!
//! The state lives here, next to the packs that produce it, and `theme` re-exports it: drawing
//! code asks `theme::active()` and never sees this file.

use std::path::PathBuf;
use std::sync::{PoisonError, RwLock};

use egui::Color32;

use crate::settings::Settings;
use crate::theme::Palette;

pub use crate::theme_brightness::{MAX as BRIGHTNESS_MAX, MIN as BRIGHTNESS_MIN};

/// What the settings file records about the look, together in one value so a change can be
/// installed in one step instead of three.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Choice {
    /// `system`, `light` or `dark`.
    pub theme: String,
    /// A pack name from the `themes` folder; `None` means the built-in palette.
    pub pack: Option<String>,
    /// Palette offset from [`BRIGHTNESS_MIN`] to [`BRIGHTNESS_MAX`].
    pub brightness: i32,
}

impl Choice {
    pub fn from_settings(settings: &Settings) -> Self {
        Self {
            theme: settings.theme.clone(),
            pack: settings.theme_name.clone(),
            brightness: settings.brightness,
        }
    }

    /// Whether this choice lands on the dark palette; `system` asks the platform.
    pub fn dark(&self) -> bool {
        match self.theme.as_str() {
            "dark" => true,
            "light" => false,
            _ => !crate::theme::system_prefers_light(),
        }
    }
}

/// The folder that holds theme packs: `themes` beside `settings.conf`.
fn folder() -> Option<PathBuf> {
    Some(crate::settings::path()?.parent()?.join("themes"))
}

/// Every pack the menu offers: the built-in ones first, then whatever the reader put in the
/// folder, sorted. The folder wins on a name collision, so a copy can be edited in place.
pub fn pack_names() -> Vec<String> {
    let mut names: Vec<String> =
        crate::theme_builtin::BUILT_IN.iter().map(|(name, _)| (*name).to_owned()).collect();
    for name in folder_names() {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// Whether a pack is a dark one, read from its own background rather than from a list.
///
/// Picking a pack sets the mode to match: a dark pack on a light page is not a taste, it is a
/// palette that cannot be read.
pub fn pack_is_dark(name: &str) -> bool {
    let pack = overrides(name);
    let Some((_, background)) = pack.iter().find(|(key, _)| key == "bg") else {
        return true;
    };
    let [red, green, blue, _] = background.to_array();
    let luma = 0.299 * f32::from(red) + 0.587 * f32::from(green) + 0.114 * f32::from(blue);
    luma < 128.0
}

/// The pack names the reader put in the folder.
fn folder_names() -> Vec<String> {
    let Some(folder) = folder() else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "conf"))
        .filter_map(|path| path.file_stem().map(|stem| stem.to_string_lossy().into_owned()))
        .collect();
    names.sort();
    names
}

/// The overrides one pack names, in file order; a missing or unreadable file is no overrides.
fn overrides(name: &str) -> Vec<(String, Color32)> {
    let Some(folder) = folder() else {
        return built_in(name);
    };
    let Ok(text) = std::fs::read_to_string(folder.join(format!("{name}.conf"))) else {
        return built_in(name);
    };
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                return None;
            }
            let (key, value) = line.split_once('=')?;
            Some((key.trim().to_owned(), colour(value)?))
        })
        .collect()
}

/// The built-in pack called `name`, parsed with the same rules a file gets.
fn built_in(name: &str) -> Vec<(String, Color32)> {
    let Some(body) = crate::theme_builtin::body(crate::theme_builtin::family(name)) else {
        return Vec::new();
    };
    body.lines()
        .filter_map(|line| {
            let (key, value) = line.split_once('=')?;
            Some((key.trim().to_owned(), colour(value)?))
        })
        .collect()
}

/// `#rrggbb`, `#rrggbbaa`, or the same without the hash. Eight digits carry alpha.
fn colour(text: &str) -> Option<Color32> {
    let hex = text.trim().trim_start_matches('#');
    if !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let pair = |at: usize| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok();
    match hex.len() {
        6 | 8 => Some(Color32::from_rgba_unmultiplied(
            pair(0)?,
            pair(2)?,
            pair(4)?,
            if hex.len() == 8 { pair(6)? } else { 255 },
        )),
        _ => None,
    }
}

/// Lay one key from a pack over the palette. An unknown key is a typo, not a reason to refuse
/// the rest of the file.
fn override_field(palette: &mut Palette, key: &str, value: Color32) {
    match key {
        "bg" | "card" => palette.card = value,
        "panel" | "chrome" => palette.chrome = value,
        "fg" | "text" => palette.text = value,
        "text2" => palette.text2 = value,
        "text3" => palette.text3 = value,
        "border" => palette.border = value,
        "border_soft" => palette.border_soft = value,
        "hover" => palette.hover = value,
        "pressed" => palette.pressed = value,
        "accent" => palette.accent = value,
        "accent_soft" => palette.accent_soft = value,
        "link" => palette.link = value,
        "selection" => palette.selection = value,
        "close_hover" => palette.close_hover = value,
        "line_band" => palette.line_band = value,
        "guide" => palette.guide = value,
        "gutter" => palette.gutter = value,
        "syntax_keyword" => palette.syntax.keyword = value,
        "syntax_string" => palette.syntax.string = value,
        "syntax_number" => palette.syntax.number = value,
        "syntax_comment" => palette.syntax.comment = value,
        "syntax_function" => palette.syntax.function = value,
        "syntax_kind" => palette.syntax.kind = value,
        "error" => palette.error = value,
        _ => {}
    }
}

/// The palette a choice lands on: the built-in one for the mode, the pack's overrides on top,
/// then the brightness offset.
pub fn resolve(choice: &Choice) -> Palette {
    let mut palette = if choice.dark() { Palette::dark() } else { Palette::light() };
    if let Some(name) = &choice.pack {
        for (key, value) in overrides(name) {
            override_field(&mut palette, &key, value);
        }
    }
    crate::theme_brightness::brightened(palette, choice.brightness).with_readable_syntax()
}

/// A palette and the mode it belongs to.
#[derive(Clone, Copy)]
struct Installed {
    palette: &'static Palette,
    dark: bool,
}

const BASE_LIGHT: Palette = Palette::light();

/// What the settings asked for. Written by `install` only.
static ACTIVE: RwLock<Installed> = RwLock::new(Installed { palette: &BASE_LIGHT, dark: false });

thread_local! {
    /// The same, resolved for the frame in progress: written by `begin_frame` only, which is why
    /// a frame can never mix two looks.
    ///
    /// A plain cell rather than a lock: this is read once per drawer per frame — in practice
    /// dozens of times a frame — while it changes only when the reader picks another theme. The
    /// lock it replaced cost a `read()` on each of those reads for the same 8 bytes.
    static FRAME: std::cell::Cell<Installed> = const {
        std::cell::Cell::new(Installed { palette: &BASE_LIGHT, dark: false })
    };
}

fn read(lock: &'static RwLock<Installed>) -> Installed {
    *lock.read().unwrap_or_else(PoisonError::into_inner)
}

/// Install one choice. The palette is leaked because every renderer holds `&'static Palette`;
/// one 84-byte palette per theme change, and a theme changes when the reader asks for it.
fn install(choice: &Choice) {
    let palette: &'static Palette = Box::leak(Box::new(resolve(choice)));
    let installed = Installed { palette, dark: choice.dark() };
    *ACTIVE.write().unwrap_or_else(PoisonError::into_inner) = installed;
}

/// The palette of the current frame.
pub fn active() -> &'static Palette {
    FRAME.with(|frame| frame.get().palette)
}

/// The installed palette and its mode, for the one caller that rebuilds the egui style before
/// the next frame can snapshot anything.
pub(crate) fn installed() -> (&'static Palette, bool) {
    let installed = read(&ACTIVE);
    (installed.palette, installed.dark)
}

/// Whether the settings ask for the dark palette.
pub fn is_dark() -> bool {
    read(&ACTIVE).dark
}

/// Whether the current frame is dark (the snapshot, not the setting).
pub fn snapshot_is_dark() -> bool {
    FRAME.with(|frame| frame.get().dark)
}

/// Resolve the palette for this frame. Called once, at the top of the frame.
pub fn begin_frame() {
    let installed = read(&ACTIVE);
    FRAME.with(|frame| frame.set(installed));
}

/// Install the palette a settings file asks for, in the mode `dark` names.
///
/// The startup path holds only the mode (`src/main.rs` resolves it before the window exists),
/// so the pack name and the brightness are read from the file here.
pub fn set_dark(dark: bool) {
    let mut choice = Choice::from_settings(&Settings::load());
    choice.theme = if dark { "dark" } else { "light" }.to_owned();
    install(&choice);
}

/// Install what the settings file asks for, with the mode `theme` names.
pub fn use_theme(ctx: &egui::Context, theme: &str) {
    let mut choice = Choice::from_settings(&Settings::load());
    choice.theme = theme.to_owned();
    use_choice(ctx, &choice);
}

/// Install a choice and rebuild the egui style from it.
pub fn use_choice(ctx: &egui::Context, choice: &Choice) {
    install(choice);
    crate::theme::apply(ctx);
}

#[cfg(test)]
mod pack_tests {
    use super::*;

    fn choice(theme: &str, pack: Option<&str>, brightness: i32) -> Choice {
        Choice { theme: theme.to_owned(), pack: pack.map(str::to_owned), brightness }
    }

    #[test]
    fn colours_parse_with_and_without_the_hash() {
        let expected = Color32::from_rgb(0x1e, 0x1e, 0x1e);
        assert_eq!(colour("#1e1e1e"), Some(expected));
        assert_eq!(colour("1e1e1e"), Some(expected));
        assert_eq!(colour("  #1E1E1E  "), Some(expected));
    }

    #[test]
    fn eight_digits_carry_alpha() {
        assert_eq!(
            colour("#11223344"),
            Some(Color32::from_rgba_unmultiplied(0x11, 0x22, 0x33, 0x44))
        );
    }

    #[test]
    fn a_short_or_unreadable_colour_is_ignored() {
        for text in ["", "#12345", "#1234567", "zzzzzz", "nope"] {
            assert_eq!(colour(text), None, "{text:?} should not be a colour");
        }
    }

    #[test]
    fn a_known_key_replaces_one_field_and_an_unknown_key_changes_nothing() {
        let mut palette = Palette::dark();
        let before = palette;
        let red = Color32::from_rgb(200, 30, 30);
        override_field(&mut palette, "fg", red);
        assert_eq!(palette.text, red);
        assert_eq!(palette.card, before.card);
        override_field(&mut palette, "no-such-key", Color32::BLACK);
        assert_eq!(palette.card, before.card);
        assert_eq!(palette.text, red);
    }

    #[test]
    fn a_missing_pack_leaves_the_built_in_palette() {
        let plain = resolve(&choice("dark", None, 0));
        assert_eq!(plain.card, Palette::dark().card);
        let missing = resolve(&choice("dark", Some("no-such-pack-here"), 0));
        assert_eq!(missing.card, Palette::dark().card);
    }

    #[test]
    fn a_choice_names_the_mode_it_lands_on() {
        assert!(choice("dark", None, 0).dark());
        assert!(!choice("light", None, 0).dark());
    }
}

/// Whether a pack reaches the palette, and whether an old name still finds one. A child module so
/// the packs file stays inside the line budget.
#[cfg(test)]
#[path = "theme_pack_tests.rs"]
mod paint_tests;
