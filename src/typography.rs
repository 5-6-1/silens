//! The font families offered for document text.
//!
//! The family and size are chosen for the whole window; configurations list them only so an
//! older per-file override keeps its meaning. The render and edit paths both resolve the chosen
//! [`Family`] through its font id, so the same face is used wherever the document is drawn.
//! Wrapping is a separate window setting, not part of this choice.

use cpui::{Font, FontKind};

use crate::i18n;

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

    /// The CPUI font kind this family draws with. The app registers the serif and custom stacks
    /// in that order at startup; without them CPUI falls back to its interface font.
    pub(crate) fn kind(self) -> FontKind {
        match self {
            Family::Mono => FontKind::Mono,
            Family::Serif => FontKind::Custom(0),
            Family::Sans => FontKind::Ui,
            Family::Custom => FontKind::Custom(1),
        }
    }

    /// The font to draw body text with.
    pub(crate) fn font(self, size: f32) -> Font {
        Font::new(self.kind(), size)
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
    fn a_font_carries_the_size_and_the_kind() {
        let font = Family::Serif.font(16.0);
        assert_eq!(font.size, 16.0);
        assert_eq!(font.kind, FontKind::Custom(0));
        assert_eq!(Family::Mono.font(12.0).kind, FontKind::Mono);
        assert_eq!(Family::Sans.font(12.0).kind, FontKind::Ui);
    }

    #[test]
    fn every_family_has_a_label() {
        for family in Family::ALL {
            assert!(!family.label().is_empty());
        }
    }
}
