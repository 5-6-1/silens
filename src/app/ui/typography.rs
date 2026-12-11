//! Typography: the family, the size, and whether rows wrap.
//!
//! It belongs to a *configuration*, not to the application: a Markdown document and a log file
//! have different needs, and the same file must look the same on the render side and the edit
//! side. Both sides ask the configuration for one [`Typography`], so they cannot drift.
//!
//! The family is stored as a number because a configuration's parameters are numeric — the same
//! mechanism that already carries the font size.

use crate::i18n;
use egui::FontId;

/// The families offered for body text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Family {
    Mono,
    Serif,
    Sans,
    /// A face the reader picked from the system's font folder.
    Custom,
}

impl Family {
    /// Every family, in menu order.
    pub(crate) const ALL: [Family; 4] = [Family::Mono, Family::Serif, Family::Sans, Family::Custom];

    /// The parameter value that means this family.
    pub(crate) fn code(self) -> f32 {
        match self {
            Family::Mono => 0.0,
            Family::Serif => 1.0,
            Family::Sans => 2.0,
            Family::Custom => 3.0,
        }
    }

    /// The family a parameter value means; anything unexpected is monospace.
    pub(crate) fn from_code(code: f32) -> Self {
        match code.round() as i32 {
            1 => Family::Serif,
            2 => Family::Sans,
            3 => Family::Custom,
            _ => Family::Mono,
        }
    }

    /// The name shown in the interface.
    pub(crate) fn label(self) -> String {
        match self {
            Family::Mono => i18n::t("family-mono"),
            Family::Serif => i18n::t("family-serif"),
            Family::Sans => i18n::t("family-sans"),
            Family::Custom => i18n::t("family-custom"),
        }
    }

    /// The family name the font stack registers.
    pub(crate) fn family(self) -> egui::FontFamily {
        match self {
            Family::Mono => egui::FontFamily::Monospace,
            Family::Serif => egui::FontFamily::Name("serif".into()),
            Family::Sans => egui::FontFamily::Name("sans".into()),
            Family::Custom => egui::FontFamily::Name("custom".into()),
        }
    }

    /// The font to draw body text with.
    pub(crate) fn font_id(self, size: f32) -> FontId {
        FontId::new(size, self.family())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_code_round_trips() {
        for family in Family::ALL {
            assert_eq!(Family::from_code(family.code()), family);
        }
    }

    #[test]
    fn an_unknown_code_falls_back_to_monospace() {
        assert_eq!(Family::from_code(9.0), Family::Mono);
        assert_eq!(Family::from_code(-1.0), Family::Mono);
    }

    #[test]
    fn a_font_id_carries_the_size_and_the_family() {
        let font = Family::Serif.font_id(16.0);
        assert_eq!(font.size, 16.0);
        assert_eq!(font.family, egui::FontFamily::Name("serif".into()));
        assert_eq!(Family::Mono.font_id(12.0).family, egui::FontFamily::Monospace);
    }

    #[test]
    fn every_family_has_a_label() {
        for family in Family::ALL {
            assert!(!family.label().is_empty());
        }
    }
}
