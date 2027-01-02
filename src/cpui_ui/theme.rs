//! Maps silens's semantic palette onto CPUI's theme tokens so the CPUI shell draws with the
//! same colours as the shipped frontend.

use cpui::{Color, Theme};

/// Converts an egui colour (including its alpha) into a CPUI colour.
pub(crate) fn color(value: egui::Color32) -> Color {
    let [r, g, b, a] = value.to_array();
    Color {
        r: f32::from(r) / 255.0,
        g: f32::from(g) / 255.0,
        b: f32::from(b) / 255.0,
        a: f32::from(a) / 255.0,
    }
}

fn mix(first: Color, second: Color, amount: f32) -> Color {
    Color {
        r: first.r + (second.r - first.r) * amount,
        g: first.g + (second.g - first.g) * amount,
        b: first.b + (second.b - first.b) * amount,
        a: first.a + (second.a - first.a) * amount,
    }
}

/// Picks black or white ink, whichever reads better on the given background.
fn ink_on(background: Color) -> Color {
    let luma = 0.2126 * background.r + 0.7152 * background.g + 0.0722 * background.b;
    if luma > 0.6 {
        Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }
    } else {
        Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }
    }
}

/// Builds the CPUI theme currently in force from the active silens palette.
pub(crate) fn theme() -> Theme {
    let palette = *crate::theme::active();
    let mut theme = if crate::theme::is_dark() { Theme::dark() } else { Theme::light() };
    let accent = color(palette.accent);
    let foreground = color(palette.text);
    theme.background = color(palette.chrome);
    theme.foreground = foreground;
    theme.surface = color(palette.card);
    theme.muted = color(palette.hover);
    theme.muted_foreground = color(palette.text2);
    theme.border = color(palette.border);
    theme.border_strong = mix(color(palette.border), color(palette.text3), 0.5);
    theme.accent = accent;
    theme.accent_hover = mix(accent, foreground, 0.12);
    theme.accent_active = mix(accent, foreground, 0.24);
    theme.accent_foreground = ink_on(accent);
    theme.secondary = color(palette.hover);
    theme.secondary_foreground = foreground;
    theme.selection = color(palette.selection);
    theme.tooltip = color(palette.chrome);
    theme.tooltip_foreground = foreground;
    theme.danger = color(palette.error);
    theme.ring = accent;
    theme
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colour_channels_keep_their_bytes() {
        let opaque = color(egui::Color32::from_rgb(255, 128, 0));
        assert!((opaque.r - 1.0).abs() < f32::EPSILON);
        assert!((opaque.g - 128.0 / 255.0).abs() < f32::EPSILON);
        assert!((opaque.b - 0.0).abs() < f32::EPSILON);
        assert!((opaque.a - 1.0).abs() < f32::EPSILON);

        // egui stores premultiplied RGBA bytes; the conversion passes them through unchanged.
        let colour = color(egui::Color32::from_rgba_premultiplied(51, 25, 0, 51));
        assert!((colour.r - 51.0 / 255.0).abs() < f32::EPSILON);
        assert!((colour.g - 25.0 / 255.0).abs() < f32::EPSILON);
        assert!((colour.b - 0.0).abs() < f32::EPSILON);
        assert!((colour.a - 51.0 / 255.0).abs() < f32::EPSILON);
    }

    #[test]
    fn palette_background_reaches_the_cpui_theme() {
        let expected = color(crate::theme::active().chrome);
        let theme = theme();
        assert!((theme.background.r - expected.r).abs() < f32::EPSILON);
        assert!((theme.background.g - expected.g).abs() < f32::EPSILON);
        assert!((theme.background.b - expected.b).abs() < f32::EPSILON);
    }
}
