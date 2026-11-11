//! Design tokens: colours, radii and the egui style.
//!
//! Two palettes (light and dark) and one active choice. Renderers never own a
//! colour: they ask for a semantic one (`theme::text()`, `theme::card()`, ...), so
//! a configuration cannot forget to adapt to the other mode - there is no set of
//! raw colours for it to forget.

use std::sync::atomic::{AtomicU8, Ordering};

use egui::{Color32, CornerRadius, Margin, Stroke};

/// One set of semantic colours. Everything the UI draws comes from here.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// Window chrome (caption + menu bar) and the status strip.
    pub chrome: Color32,
    /// The paper: editor and folder list.
    pub card: Color32,
    pub border: Color32,
    pub border_soft: Color32,
    pub text: Color32,
    pub text2: Color32,
    pub text3: Color32,
    /// Accent, used sparingly (active tab, selection, links).
    pub accent: Color32,
    pub accent_soft: Color32,
    /// Selected text.
    pub selection: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    /// Hover fill of the close button.
    pub close_hover: Color32,
    /// The current-line band behind the caret.
    pub line_band: Color32,
    /// Indentation guides.
    pub guide: Color32,
    /// Line numbers.
    pub gutter: Color32,
    /// Search hits.
    /// Error messages (a red that reads on both papers).
    pub error: Color32,
}

impl Palette {
    /// A search hit: the selection's colour, softened, so the two read as one family.
    pub fn find_hit(&self) -> Color32 {
        blend(self.selection, self.card, 0.45)
    }

    /// The hit the reader is on: the selection itself, which is what the caret selects with.
    pub fn find_current(&self) -> Color32 {
        self.selection
    }

    /// The Windows Notepad look: one continuous chrome band, one accent blue.
    pub const fn light() -> Self {
        Self {
            chrome: Color32::from_rgb(247, 247, 247),
            card: Color32::WHITE,
            border: Color32::from_rgb(229, 229, 229),
            border_soft: Color32::from_rgb(240, 240, 240),
            text: Color32::from_rgb(27, 27, 27),
            text2: Color32::from_rgb(95, 95, 95),
            text3: Color32::from_rgb(138, 138, 138),
            accent: Color32::from_rgb(0, 103, 192),
            accent_soft: Color32::from_rgb(229, 241, 251),
            selection: Color32::from_rgb(173, 214, 255),
            hover: Color32::from_rgb(237, 237, 237),
            pressed: Color32::from_rgb(229, 229, 229),
            close_hover: Color32::from_rgb(196, 43, 28),
            line_band: Color32::from_rgba_premultiplied(27, 34, 40, 40),
            guide: Color32::from_rgb(228, 232, 238),
            gutter: Color32::from_rgb(156, 163, 175),
            error: Color32::from_rgb(196, 43, 28),
        }
    }

    /// The same structure with VSCode-dark-like values.
    pub const fn dark() -> Self {
        Self {
            chrome: Color32::from_rgb(37, 37, 38),
            card: Color32::from_rgb(30, 30, 30),
            border: Color32::from_rgb(60, 60, 60),
            border_soft: Color32::from_rgb(48, 48, 48),
            text: Color32::from_rgb(214, 214, 214),
            text2: Color32::from_rgb(160, 160, 160),
            text3: Color32::from_rgb(122, 122, 122),
            accent: Color32::from_rgb(0, 120, 212),
            accent_soft: Color32::from_rgb(38, 79, 120),
            selection: Color32::from_rgb(38, 79, 120),
            hover: Color32::from_rgb(52, 52, 54),
            pressed: Color32::from_rgb(64, 64, 66),
            close_hover: Color32::from_rgb(196, 43, 28),
            line_band: Color32::from_rgba_premultiplied(16, 34, 52, 110),
            guide: Color32::from_rgb(58, 58, 60),
            gutter: Color32::from_rgb(120, 124, 130),
            error: Color32::from_rgb(244, 135, 113),
        }
    }
}

/// What the settings asked for. Written by `set_dark` only.
static ACTIVE: AtomicU8 = AtomicU8::new(0);
/// The palette resolved for the current frame. Written by `begin_frame` only, which
/// is why a frame can never mix the two looks.
static SNAPSHOT: AtomicU8 = AtomicU8::new(0);

const LIGHT: Palette = Palette::light();
const DARK: Palette = Palette::dark();

/// Switch the whole application between palettes.
pub fn set_dark(dark: bool) {
    ACTIVE.store(u8::from(dark), Ordering::Relaxed);
}

pub fn is_dark() -> bool {
    ACTIVE.load(Ordering::Relaxed) == 1
}

/// Resolve the palette for this frame. Called once, at the top of the frame; every
/// colour below reads the snapshot, so no drawing code decides again.
pub fn begin_frame() {
    SNAPSHOT.store(ACTIVE.load(Ordering::Relaxed), Ordering::Relaxed);
}

/// Whether the current frame is dark (the snapshot, not the setting).
pub fn snapshot_is_dark() -> bool {
    SNAPSHOT.load(Ordering::Relaxed) == 1
}

/// The palette of the current frame.
pub fn active() -> &'static Palette {
    if SNAPSHOT.load(Ordering::Relaxed) == 1 { &DARK } else { &LIGHT }
}

/// Ask the system whether applications should use the light theme.
///
/// Reads `AppsUseLightTheme` from the registry; anything unexpected means light.
pub fn system_prefers_light() -> bool {
    #[cfg(windows)]
    {
        let output = std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "/v",
                "AppsUseLightTheme",
            ])
            .output();
        if let Ok(output) = output {
            let text = String::from_utf8_lossy(&output.stdout);
            if let Some(value) = text.split("REG_DWORD").nth(1) {
                return !value.trim().starts_with("0x0");
            }
        }
        true
    }
    #[cfg(not(windows))]
    {
        true
    }
}

macro_rules! token {
    ($($name:ident),* $(,)?) => {
        $(
            pub fn $name() -> Color32 {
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

pub const CAPTION_H: f32 = 40.0;
pub const MENUBAR_H: f32 = 36.0;
pub const STATUS_H: f32 = 24.0;
pub const WINDOW_BTN_W: f32 = 46.0;

pub fn radius_md() -> CornerRadius {
    CornerRadius::same(8)
}

pub fn radius_sm() -> CornerRadius {
    CornerRadius::same(6)
}

/// Frame for a text input: a hairline border and a card background, so a
/// focused field never draws egui's accent ring around the whole box.
pub fn field() -> egui::Frame {
    egui::Frame::new()
        .fill(card())
        .stroke(Stroke::new(1.0, border()))
        .corner_radius(radius_sm())
        .inner_margin(Margin::symmetric(6, 3))
}

/// The name of the theme in force: the right column of the 外观 row.
pub fn theme_name(theme: &str) -> &'static str {
    match theme {
        "dark" => "暗色",
        "light" => "明亮",
        _ => "跟随系统",
    }
}

/// Switch to the next theme, apply it, and record it in the settings file.
///
/// The system choice sits between the two fixed ones: from there one click can reach either
/// fixed theme, which is what a reader looking for "darker" or "lighter" needs.
pub fn cycle(ctx: &egui::Context, settings: &mut crate::settings::Settings) {
    let next = match settings.theme.as_str() {
        "dark" => "system",
        "light" => "dark",
        _ => "light",
    };
    settings.theme = next.to_owned();
    use_theme(ctx, next);
    settings.save();
}

/// Apply a named theme to a live window; `system` asks the platform which way it leans.
pub fn use_theme(ctx: &egui::Context, theme: &str) {
    let dark = match theme {
        "dark" => true,
        "light" => false,
        _ => !system_prefers_light(),
    };
    set_dark(dark);
    apply(ctx);
}

pub fn apply(ctx: &egui::Context) {
    let dark = is_dark();
    // The setting is authoritative here: `apply` runs from the menu callback, before
    // the next frame snapshots anything.
    let p = if dark { &DARK } else { &LIGHT };
    let mut visuals = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    visuals.panel_fill = p.chrome;
    visuals.window_fill = p.card;
    visuals.extreme_bg_color = p.card;
    visuals.faint_bg_color =
        if dark { Color32::from_rgb(34, 34, 34) } else { Color32::from_rgb(250, 250, 250) };
    visuals.override_text_color = Some(p.text);
    visuals.selection.bg_fill = p.selection;
    visuals.selection.stroke = Stroke::new(1.0, p.accent);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border_soft);
    visuals.widgets.noninteractive.bg_fill = Color32::TRANSPARENT;
    visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    visuals.widgets.inactive.bg_stroke = Stroke::new(0.0, Color32::TRANSPARENT);
    visuals.widgets.hovered.weak_bg_fill = p.hover;
    visuals.widgets.hovered.bg_fill = p.hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(0.0, Color32::TRANSPARENT);
    visuals.widgets.active.weak_bg_fill = p.pressed;
    visuals.widgets.active.bg_fill = p.pressed;
    visuals.widgets.active.bg_stroke = Stroke::new(0.0, Color32::TRANSPARENT);
    // Modern popups: rounded, soft shadow, roomy menu margin.
    visuals.window_corner_radius = radius_md();
    visuals.menu_corner_radius = radius_md();
    visuals.window_shadow = egui::epaint::Shadow {
        offset: [0, 4],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(if dark { 90 } else { 30 }),
    };
    visuals.popup_shadow = visuals.window_shadow;
    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = radius_sm();
    }
    // Pin egui to our palette: the machine's own preference must not override it.
    let theme = if dark { egui::Theme::Dark } else { egui::Theme::Light };
    let preference = if dark { egui::ThemePreference::Dark } else { egui::ThemePreference::Light };
    ctx.set_theme(preference);
    ctx.set_visuals_of(theme, visuals.clone());
    ctx.set_visuals(visuals);
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(6.0, 4.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.menu_margin = Margin::same(8);
        style.spacing.interact_size = egui::vec2(48.0, 26.0);
        style.interaction.tooltip_delay = 0.6;
    });
}

/// Mix `over` into `base` by `amount` (0..1), keeping the alpha of `base`.
fn blend(base: Color32, over: Color32, amount: f32) -> Color32 {
    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * amount.clamp(0.0, 1.0)) as u8;
    Color32::from_rgba_unmultiplied(
        mix(base.r(), over.r()),
        mix(base.g(), over.g()),
        mix(base.b(), over.b()),
        base.a(),
    )
}
#[cfg(test)]
mod palette_tests {
    use super::*;

    #[test]
    fn every_token_resolves_in_both_palettes() {
        for dark in [false, true] {
            set_dark(dark);
            begin_frame();
            let palette = active();
            assert_eq!(text(), palette.text);
            assert_eq!(card(), palette.card);
            assert_eq!(palette.error.to_array()[3], 255);
        }
    }

    #[test]
    fn a_blend_moves_each_channel_towards_the_other_colour() {
        let mixed = blend(Color32::from_rgb(0, 0, 0), Color32::from_rgb(100, 200, 40), 0.5);
        assert_eq!((mixed.r(), mixed.g(), mixed.b()), (50, 100, 20));
        assert_eq!(blend(Color32::WHITE, Color32::BLACK, 0.0), Color32::WHITE);
        assert_eq!(blend(Color32::WHITE, Color32::BLACK, 1.0), Color32::BLACK);
    }

    #[test]
    fn a_hit_and_a_selection_are_the_same_family() {
        // The two must not be unrelated colours: a hit is the selection blended towards the
        // card, and the current hit is the selection itself.
        let palette = active();
        assert_eq!(palette.find_current(), palette.selection);
        assert_ne!(palette.find_hit(), palette.selection);
    }
}
