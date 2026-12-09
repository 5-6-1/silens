//! Design tokens: colours, radii and the egui style.
//!
//! Two palettes (light and dark) and one active choice. Renderers never own a
//! colour: they ask for a semantic one (`theme::text()`, `theme::card()`, ...), so
//! a configuration cannot forget to adapt to the other mode - there is no set of
//! raw colours for it to forget.

use egui::{Color32, CornerRadius, Margin, Stroke};

// Packs and the palette in force live in their own file: this one keeps the tokens and the
// egui style, which is where a colour is defined rather than where it is chosen.
#[path = "theme_packs.rs"]
mod packs;

/// The colours a palette derives from its own paper: they cannot be a pack's to forget.
#[path = "theme_derived.rs"]
mod derived;

pub use packs::{
    BRIGHTNESS_MAX, BRIGHTNESS_MIN, Choice, active, begin_frame, is_dark, pack_is_dark, pack_names,
    set_dark, snapshot_is_dark, use_choice, use_theme,
};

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
    /// A link's ink: the one colour that says "this word opens something".
    pub link: Color32,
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
    /// The token colours syntax highlighting paints with.
    pub syntax: Syntax,
    /// Search hits.
    /// Error messages (a red that reads on both papers).
    pub error: Color32,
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
    pub keyword: Color32,
    pub string: Color32,
    pub number: Color32,
    pub comment: Color32,
    pub function: Color32,
    pub kind: Color32,
}

impl Palette {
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
            link: Color32::from_rgb(11, 107, 203),
            selection: Color32::from_rgb(173, 214, 255),
            hover: Color32::from_rgb(237, 237, 237),
            pressed: Color32::from_rgb(229, 229, 229),
            close_hover: Color32::from_rgb(196, 43, 28),
            line_band: Color32::from_rgba_premultiplied(27, 34, 40, 40),
            guide: Color32::from_rgb(228, 232, 238),
            gutter: Color32::from_rgb(156, 163, 175),
            // The family's light default (Material Lighter's own tokens).
            syntax: Syntax {
                keyword: Color32::from_rgb(0x94, 0x5E, 0xB8),
                string: Color32::from_rgb(0x91, 0xB8, 0x59),
                number: Color32::from_rgb(0xF7, 0x6D, 0x47),
                comment: Color32::from_rgb(0xAA, 0xBF, 0xC9),
                function: Color32::from_rgb(0x61, 0x82, 0xB8),
                kind: Color32::from_rgb(0xE2, 0x93, 0x1D),
            },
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
            // 122 was 3.6:1 on the chrome band — under the 4.5:1 the status strip needs to be
            // read rather than glanced at. 138 is 4.9:1 and still clearly quieter than `text2`.
            text3: Color32::from_rgb(138, 138, 138),
            accent: Color32::from_rgb(0, 120, 212),
            accent_soft: Color32::from_rgb(38, 79, 120),
            link: Color32::from_rgb(108, 180, 240),
            selection: Color32::from_rgb(38, 79, 120),
            hover: Color32::from_rgb(52, 52, 54),
            pressed: Color32::from_rgb(64, 64, 66),
            close_hover: Color32::from_rgb(196, 43, 28),
            line_band: Color32::from_rgba_premultiplied(16, 34, 52, 110),
            guide: Color32::from_rgb(58, 58, 60),
            gutter: Color32::from_rgb(120, 124, 130),
            // The family's dark default (Material Palenight's own tokens).
            syntax: Syntax {
                keyword: Color32::from_rgb(0xC7, 0x92, 0xEA),
                string: Color32::from_rgb(0xC3, 0xE8, 0x8D),
                number: Color32::from_rgb(0xF7, 0x8C, 0x6C),
                comment: Color32::from_rgb(0x67, 0x6E, 0x95),
                function: Color32::from_rgb(0x82, 0xAA, 0xFF),
                kind: Color32::from_rgb(0xFF, 0xCB, 0x6B),
            },
            error: Color32::from_rgb(244, 135, 113),
        }
    }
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

/// A tab's type colour, toned down for a dark band.
///
/// The same hex that reads as a friendly dot on white paper (`#9A6CB8`) reads as fluorescent
/// against `#252526`. Text ink is softened by the pack itself; a *marker* has to live in the same
/// softened world, so it is mixed toward the theme's own neutral and keeps its hue without the
/// neon.
pub(crate) fn tab_colour(colour: Color32) -> Color32 {
    if is_dark() { blend(colour, Color32::from_rgb(158, 164, 174), 0.42) } else { colour }
}

/// The colour of the `depth`th bracket level, for rainbow brackets.
///
/// Six steps around the hue wheel from the palette's accent, so the colours belong to the theme
/// instead of fighting it — a pack with a green accent gives green-to-blue brackets. Saturation
/// is capped and value raised where the theme is dark, because a bracket has to be readable at
/// 13 points while the text around it is the normal foreground colour.
pub fn bracket(depth: usize) -> Color32 {
    use egui::ecolor::Hsva;
    let accent = Hsva::from(active().accent);
    let dark = is_dark();
    let step = 1.0 / 6.0;
    let hue = (accent.h + depth as f32 * step).rem_euclid(1.0);
    let saturation = if dark { accent.s.clamp(0.35, 0.75) } else { accent.s.clamp(0.45, 0.85) };
    let value = if dark { accent.v.max(0.85) } else { accent.v.clamp(0.25, 0.7) };
    Color32::from(Hsva::new(hue, saturation, value, 1.0))
}

pub const CAPTION_H: f32 = 40.0;
pub const MENUBAR_H: f32 = 36.0;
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

pub fn radius_md() -> CornerRadius {
    CornerRadius::same(8)
}

pub fn radius_sm() -> CornerRadius {
    CornerRadius::same(6)
}

// The chrome surfaces, the five surface levels, and whether Mica may show through the bands.
mod chrome;
pub(crate) use self::chrome::{band, chip, floating, paint_chip, paint_surface};
mod surfaces;
pub use self::surfaces::{Surface, surface};
mod mica;
pub(crate) use self::mica::{active as mica, enable as enable_mica};
#[cfg(test)]
pub(crate) use self::mica::{forget as forget_mica, pretend as pretend_mica};

/// Frame for a text input: a hairline border and a card background, so a
/// focused field never draws egui's accent ring around the whole box.
pub fn field() -> egui::Frame {
    egui::Frame::new()
        .fill(surface(Surface::Low))
        .stroke(Stroke::new(1.0, border()))
        .corner_radius(radius_sm())
        .inner_margin(Margin::symmetric(6, 3))
}

pub fn apply(ctx: &egui::Context) {
    // The installed palette is authoritative here, not the snapshot: `apply` runs from the menu
    // callback, before the next frame snapshots anything.
    let (p, dark) = packs::installed();
    let mut visuals = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    visuals.panel_fill = p.chrome;
    visuals.window_fill = p.card;
    visuals.extreme_bg_color = p.card;
    visuals.faint_bg_color = p.faint_surface();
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
        // egui outlines "unaligned" widgets in debug builds only (the red box a heading got in
        // the debug binary). It is egui's own overlay, not something this program drew, and it
        // should not appear even there.
        style.debug.show_unaligned = false;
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
#[path = "theme_tests.rs"]
mod palette_tests;

#[cfg(test)]
#[path = "theme_cursor_tests.rs"]
mod cursor_tests;
#[path = "theme_readable.rs"]
mod readable;
