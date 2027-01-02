//! Design tokens: colours and radii.
//!
//! `Palette` holds the semantic tokens and radii. The active choice carries the light/dark mode,
//! an optional named pack and a brightness level; `theme_packs` resolves those layers to the
//! per-frame palette. Renderers and widgets ask for semantic colours (`theme::text()`,
//! `theme::card()`, ...), so light/dark mode and packs reach every surface together.
//!
//! The colours are CPUI's own `Color`: CPUI is the only frontend, so no toolkit conversion lives
//! here.

use cpui::Color;

// Packs and the palette in force live in their own file: this one keeps the tokens.
#[path = "theme_packs.rs"]
mod packs;

/// The palette as a table of names and colours: one list for pack files and for `--cmd theme`.
#[path = "theme_fields.rs"]
pub(crate) mod fields;

/// The system's own light/dark answer, asked in one place.
#[path = "theme_system.rs"]
mod system;
pub use system::system_prefers_light;

/// The colours a palette derives from its own paper: they cannot be a pack's to forget.
#[path = "theme_derived.rs"]
mod derived;

pub use packs::{
    Choice, active, begin_frame, is_dark, pack_names, set_dark, snapshot_is_dark, use_choice,
    use_theme,
};

/// An opaque colour from 8-bit channels, usable in `const` palette definitions.
pub(crate) const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color { r: r as f32 / 255.0, g: g as f32 / 255.0, b: b as f32 / 255.0, a: 1.0 }
}

/// A colour with straight alpha from 8-bit channels.
pub(crate) const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color { r: r as f32 / 255.0, g: g as f32 / 255.0, b: b as f32 / 255.0, a: a as f32 / 255.0 }
}

/// The 8-bit value of a 0–1 channel, rounded the way `Color` packs it.
pub(crate) fn byte(channel: f32) -> u8 {
    (channel.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// One set of semantic colours. Everything the UI draws comes from here.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// Window chrome (caption + menu bar) and the status strip.
    pub chrome: Color,
    /// The paper: editor and folder list.
    pub card: Color,
    pub border: Color,
    pub border_soft: Color,
    pub text: Color,
    pub text2: Color,
    pub text3: Color,
    /// Accent, used sparingly (active tab, selection, links).
    pub accent: Color,
    pub accent_soft: Color,
    /// A link's ink: the one colour that says "this word opens something".
    pub link: Color,
    /// Selected text.
    pub selection: Color,
    pub hover: Color,
    pub pressed: Color,
    /// Hover fill of the close button.
    pub close_hover: Color,
    /// The current-line band behind the caret.
    pub line_band: Color,
    /// Indentation guides.
    pub guide: Color,
    /// Line numbers.
    pub gutter: Color,
    /// The token colours syntax highlighting paints with.
    pub syntax: Syntax,
    /// Error messages (a red that reads on both papers).
    pub error: Color,
}

/// The colours a code token gets.
///
/// They live in the palette rather than in the highlighter because a pack that changes the paper
/// has to change the ink too: Monokai's pale green string on the light family's near-white page is
/// not a taste, it is unreadable. The values come from the same scheme file as the rest of a pack
/// (`DEFAULT_KEYWORD`, `DEFAULT_STRING`, `DEFAULT_NUMBER`, `DEFAULT_LINE_COMMENT`,
/// `DEFAULT_FUNCTION_DECLARATION`, `DEFAULT_CLASS_NAME`).
#[derive(Clone, Copy, Debug)]
pub struct Syntax {
    pub keyword: Color,
    pub string: Color,
    pub number: Color,
    pub comment: Color,
    pub function: Color,
    pub kind: Color,
}

impl Palette {
    /// The Windows Notepad look: one continuous chrome band, one accent blue.
    pub const fn light() -> Self {
        Self {
            chrome: rgb(247, 247, 247),
            card: rgb(255, 255, 255),
            border: rgb(229, 229, 229),
            border_soft: rgb(240, 240, 240),
            text: rgb(27, 27, 27),
            text2: rgb(95, 95, 95),
            text3: rgb(138, 138, 138),
            accent: rgb(0, 103, 192),
            accent_soft: rgb(229, 241, 251),
            link: rgb(11, 107, 203),
            selection: rgb(173, 214, 255),
            hover: rgb(237, 237, 237),
            pressed: rgb(229, 229, 229),
            close_hover: rgb(196, 43, 28),
            line_band: rgba(27, 34, 40, 40),
            guide: rgb(228, 232, 238),
            gutter: rgb(156, 163, 175),
            // The family's light default (Material Lighter's own tokens).
            syntax: Syntax {
                keyword: rgb(0x94, 0x5E, 0xB8),
                string: rgb(0x91, 0xB8, 0x59),
                number: rgb(0xF7, 0x6D, 0x47),
                comment: rgb(0xAA, 0xBF, 0xC9),
                function: rgb(0x61, 0x82, 0xB8),
                kind: rgb(0xE2, 0x93, 0x1D),
            },
            error: rgb(196, 43, 28),
        }
    }

    /// The same structure with VSCode-dark-like values.
    pub const fn dark() -> Self {
        Self {
            chrome: rgb(37, 37, 38),
            card: rgb(30, 30, 30),
            border: rgb(60, 60, 60),
            border_soft: rgb(48, 48, 48),
            text: rgb(214, 214, 214),
            text2: rgb(160, 160, 160),
            // 122 was 3.6:1 on the chrome band — under the 4.5:1 the status strip needs to be
            // read rather than glanced at. 138 is 4.9:1 and still clearly quieter than `text2`.
            text3: rgb(138, 138, 138),
            accent: rgb(0, 120, 212),
            accent_soft: rgb(38, 79, 120),
            link: rgb(108, 180, 240),
            selection: rgb(38, 79, 120),
            hover: rgb(52, 52, 54),
            pressed: rgb(64, 64, 66),
            close_hover: rgb(196, 43, 28),
            line_band: rgba(16, 34, 52, 110),
            guide: rgb(58, 58, 60),
            gutter: rgb(120, 124, 130),
            // The family's dark default (Material Palenight's own tokens).
            syntax: Syntax {
                keyword: rgb(0xC7, 0x92, 0xEA),
                string: rgb(0xC3, 0xE8, 0x8D),
                number: rgb(0xF7, 0x8C, 0x6C),
                comment: rgb(0x67, 0x6E, 0x95),
                function: rgb(0x82, 0xAA, 0xFF),
                kind: rgb(0xFF, 0xCB, 0x6B),
            },
            error: rgb(244, 135, 113),
        }
    }
}

macro_rules! token {
    ($($name:ident),* $(,)?) => {
        $(
            pub fn $name() -> Color {
                active().$name
            }
        )*
    };
}

token!(
    chrome,
    card,
    border,
    text,
    text2,
    text3,
    accent,
    accent_soft,
    hover,
    close_hover,
    line_band,
    guide,
    error,
);

/// A tab's type colour, toned down for a dark band.
///
/// The same hex that reads as a friendly dot on white paper (`#9A6CB8`) reads as fluorescent
/// against `#252526`. Text ink is softened by the pack itself; a *marker* has to live in the same
/// softened world, so it is mixed toward the theme's own neutral and keeps its hue without the
/// neon.
pub(crate) fn tab_colour(colour: Color) -> Color {
    if is_dark() { blend(colour, rgb(158, 164, 174), 0.42) } else { colour }
}

/// The colour of the `depth`th bracket level, for rainbow brackets.
///
/// Six steps around the hue wheel from the palette's accent, so the colours belong to the theme
/// instead of fighting it — a pack with a green accent gives green-to-blue brackets. Saturation
/// is capped and value raised where the theme is dark, because a bracket has to be readable at
/// 13 points while the text around it is the normal foreground colour.
pub fn bracket(depth: usize) -> Color {
    let accent = active().accent;
    let (hue, saturation, value) = rgb_to_hsv(accent);
    let dark = is_dark();
    let hue = (hue + depth as f32 / 6.0).rem_euclid(1.0);
    let saturation = if dark { saturation.clamp(0.35, 0.75) } else { saturation.clamp(0.45, 0.85) };
    let value = if dark { value.max(0.85) } else { value.clamp(0.25, 0.7) };
    hsv_to_rgb(hue, saturation, value, 1.0)
}

/// RGB (0–1) to hue (0–1), saturation and value.
fn rgb_to_hsv(colour: Color) -> (f32, f32, f32) {
    let max = colour.r.max(colour.g).max(colour.b);
    let min = colour.r.min(colour.g).min(colour.b);
    let delta = max - min;
    let hue = if delta < 1e-6 {
        0.0
    } else if max == colour.r {
        ((colour.g - colour.b) / delta).rem_euclid(6.0) / 6.0
    } else if max == colour.g {
        ((colour.b - colour.r) / delta + 2.0) / 6.0
    } else {
        ((colour.r - colour.g) / delta + 4.0) / 6.0
    };
    let saturation = if max <= 1e-6 { 0.0 } else { delta / max };
    (hue, saturation, max)
}

/// Hue (0–1), saturation and value to RGB, with straight alpha.
fn hsv_to_rgb(hue: f32, saturation: f32, value: f32, alpha: f32) -> Color {
    let sector = hue.rem_euclid(1.0) * 6.0;
    let chroma = value * saturation;
    let second = chroma * (1.0 - (sector.rem_euclid(2.0) - 1.0).abs());
    let (r, g, b) = match sector as u32 {
        0 => (chroma, second, 0.0),
        1 => (second, chroma, 0.0),
        2 => (0.0, chroma, second),
        3 => (0.0, second, chroma),
        4 => (second, 0.0, chroma),
        _ => (chroma, 0.0, second),
    };
    let offset = value - chroma;
    Color { r: r + offset, g: g + offset, b: b + offset, a: alpha }
}

/// Rotate a colour's HSL hue while keeping its saturation, lightness and alpha.
pub(crate) fn turned(colour: Color, degrees: f32) -> Color {
    let (r, g, b) = (colour.r, colour.g, colour.b);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let lightness = (max + min) * 0.5;
    let delta = max - min;
    if delta < 1e-6 {
        return colour;
    }
    let saturation = delta / (1.0 - (2.0 * lightness - 1.0).abs());
    let base = if max == r {
        60.0 * ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    let hue = (base + degrees).rem_euclid(360.0);
    let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
    let sector = hue / 60.0;
    let second = chroma * (1.0 - (sector.rem_euclid(2.0) - 1.0).abs());
    let (r1, g1, b1) = match sector as u32 {
        0 => (chroma, second, 0.0),
        1 => (second, chroma, 0.0),
        2 => (0.0, chroma, second),
        3 => (0.0, second, chroma),
        4 => (second, 0.0, chroma),
        _ => (chroma, 0.0, second),
    };
    let offset = lightness - chroma * 0.5;
    Color { r: r1 + offset, g: g1 + offset, b: b1 + offset, a: colour.a }
}

/// How bright a colour reads, on the 0–255 scale.
pub(crate) fn luma(colour: Color) -> f32 {
    0.299 * colour.r * 255.0 + 0.587 * colour.g * 255.0 + 0.114 * colour.b * 255.0
}

/// The two rows above the page. They are chrome, not content, so they are as short as the
/// type inside them allows: a 34 point caption holds a 26 point tab with four points over it,
/// and a 30 point menu bar holds a 13 point label that is centred, not boxed. Notepad — the
/// thing a reader compares this to — spends 34 and 30, and matching it keeps the page's first
/// line where the eye expects it.
pub const CAPTION_H: f32 = 34.0;
pub const MENUBAR_H: f32 = 30.0;
pub const STATUS_H: f32 = 24.0;
/// The prompt line above the status strip, where a query is typed and a note is left.
/// Reserved even when empty, so opening a prompt does not shift the page under the reader.
pub const PROMPT_H: f32 = 22.0;
/// The gap that separates the prompt line from the status strip. The two rows say different
/// things — one is being typed into, the other is a readout — so they must not read as one bar.
pub const PROMPT_GAP: f32 = 4.0;
/// Both rows together, which is what a card has to stay above.
pub const STRIPS_H: f32 = STATUS_H + PROMPT_GAP + PROMPT_H;
pub const WINDOW_BTN_W: f32 = 46.0;

pub fn radius_md() -> f32 {
    8.0
}

pub fn radius_sm() -> f32 {
    6.0
}

// The chrome surfaces, the five surface levels, and whether Mica may show through the bands.
mod chrome;
pub(crate) use self::chrome::band;
mod surfaces;
pub use self::surfaces::{Surface, surface};
mod mica;
pub(crate) use self::mica::{active as mica, enable as enable_mica};
#[cfg(test)]
pub(crate) use self::mica::{forget as forget_mica, pretend as pretend_mica};

/// The CPUI theme built from the palette currently installed.
///
/// The shell hands this to CPUI when a window is created and again after a theme choice changes;
/// the palette stays the single source of truth for every semantic colour.
pub fn cpui_theme() -> cpui::Theme {
    let p = packs::installed().0;
    let dark = packs::installed().1;
    let mut theme = if dark { cpui::Theme::dark() } else { cpui::Theme::light() };
    theme.background = p.card;
    theme.foreground = p.text;
    theme.surface = p.card;
    theme.muted = p.hover;
    theme.muted_foreground = p.text2;
    theme.border = p.border;
    theme.border_strong = p.accent;
    theme.accent = p.accent;
    theme.accent_hover = blend(p.accent, p.text, 0.12);
    theme.accent_active = blend(p.accent, p.card, 0.18);
    theme.accent_foreground =
        if luma(p.accent) > 150.0 { rgb(0, 0, 0) } else { rgb(255, 255, 255) };
    theme.secondary = p.hover;
    theme.secondary_foreground = p.text;
    theme.danger = p.close_hover;
    theme.danger_hover = blend(p.close_hover, p.text, 0.15);
    theme.danger_active = blend(p.close_hover, p.card, 0.2);
    theme.danger_foreground = rgb(255, 255, 255);
    theme.selection = p.selection;
    theme.ring = p.accent;
    theme.shadow = rgba(0, 0, 0, if dark { 0.4 } else { 0.14 });
    theme.scrim = rgba(0, 0, 0, if dark { 0.5 } else { 0.3 });
    theme.tooltip = p.card;
    theme.tooltip_foreground = p.text;
    theme.font_size = 14.0;
    theme.font_size_sm = 12.0;
    theme.font_size_heading = 16.0;
    theme.font_size_title = 20.0;
    theme.radius_sm = radius_sm();
    theme.radius = radius_sm();
    theme.radius_lg = radius_md();
    theme
}

/// Mix `over` into `base` by `amount` (0..1), keeping the alpha of `base`.
pub(crate) fn blend(base: Color, over: Color, amount: f32) -> Color {
    let amount = amount.clamp(0.0, 1.0);
    let mix = |a: f32, b: f32| a + (b - a) * amount;
    Color { r: mix(base.r, over.r), g: mix(base.g, over.g), b: mix(base.b, over.b), a: base.a }
}

#[cfg(test)]
#[path = "theme_tests.rs"]
mod palette_tests;

#[cfg(test)]
#[path = "theme_cursor_tests.rs"]
mod cursor_tests;
#[path = "theme_readable.rs"]
mod readable;
