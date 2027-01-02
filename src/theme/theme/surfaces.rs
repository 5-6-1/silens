//! The five M3 surface levels, in one place.
//!
//! A palette states two colours that matter for depth: the paper (`card`) and the accent. Every
//! level above the paper is the accent tinted over it, which is Material 3's elevation tint. Doing
//! it this way means the direction follows the paper on its own — on a dark paper a higher panel
//! lifts toward the light, on a light paper it settles away from white — instead of a second
//! light/dark table that a theme pack could forget to carry.

use cpui::Color;

use super::{Palette, active, blend};

/// The five M3 surface levels: the paper is the lowest, a floating card the highest.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Surface {
    Lowest,
    Low,
    Base,
    High,
    Highest,
}

impl Surface {
    /// The tint amount M3 uses for this level.
    pub(super) fn tint(self) -> f32 {
        match self {
            Self::Lowest => 0.0,
            Self::Low => 0.03,
            Self::Base => 0.05,
            Self::High => 0.08,
            Self::Highest => 0.11,
        }
    }
}

impl Palette {
    /// How far a surface sits above the paper, in the five steps M3 draws.
    pub(super) fn surface(&self, level: Surface) -> Color {
        blend(self.card, self.accent, level.tint())
    }
}

/// A surface at one of the five levels, above the paper.
pub fn surface(level: Surface) -> Color {
    active().surface(level)
}
