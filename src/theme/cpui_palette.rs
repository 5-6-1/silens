//! Bridge from the egui palette to the CPUI render contract's colour mirror.
//!
//! This is the only place that knows both colour types; CPUI renderers receive [`CpuiPalette`]
//! and never touch `egui::Color32`.

#![allow(
    dead_code,
    reason = "the CPUI shell that builds a CpuiPalette lands with the frame pipeline"
)]

use cpui::Color;
use egui::Color32;

use super::Palette;
use crate::configure::{CpuiPalette, CpuiSyntax};

fn color(value: Color32) -> Color {
    Color {
        r: f32::from(value.r()) / 255.0,
        g: f32::from(value.g()) / 255.0,
        b: f32::from(value.b()) / 255.0,
        a: f32::from(value.a()) / 255.0,
    }
}

/// Mirrors every semantic token of the active egui palette for CPUI drawing.
pub(crate) fn from_palette(palette: &Palette) -> CpuiPalette {
    let syntax = palette.syntax;
    CpuiPalette {
        chrome: color(palette.chrome),
        card: color(palette.card),
        border: color(palette.border),
        border_soft: color(palette.border_soft),
        text: color(palette.text),
        text2: color(palette.text2),
        text3: color(palette.text3),
        accent: color(palette.accent),
        accent_soft: color(palette.accent_soft),
        link: color(palette.link),
        selection: color(palette.selection),
        hover: color(palette.hover),
        pressed: color(palette.pressed),
        close_hover: color(palette.close_hover),
        line_band: color(palette.line_band),
        guide: color(palette.guide),
        gutter: color(palette.gutter),
        syntax: CpuiSyntax {
            keyword: color(syntax.keyword),
            string: color(syntax.string),
            number: color(syntax.number),
            comment: color(syntax.comment),
            function: color(syntax.function),
            kind: color(syntax.kind),
        },
        error: color(palette.error),
    }
}
