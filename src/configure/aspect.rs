//! The one property a configuration has: read-only or editable.

/// Two properties and no third: a read-only configuration can only be looked at, an editable one
/// can also be changed.
///
/// An editable configuration always renders as well — it has to, or it would have no body — so
/// "editing" means `render + edit`. That is why [`Aspect::Edit`] answers `true` to both questions
/// below: the shell asks "can this be edited" and "does this draw itself", and an editor answers yes
/// to both. What a body *is* (text, a rendered page, anything else) is the configuration's business,
/// never the shell's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aspect {
    /// Read-only: draws, cannot be changed.
    Render,
    /// Editable: draws and can be changed.
    Edit,
}
impl Aspect {
    /// The name shown in the interface.
    pub fn label(self) -> String {
        match self {
            Self::Render => crate::i18n::t("aspect-render"),
            Self::Edit => crate::i18n::t("aspect-edit"),
        }
    }

    /// Whether a configuration of this aspect can present the given side.
    pub fn presents(self, side: Aspect) -> bool {
        match side {
            Self::Render => true,
            Self::Edit => self == Self::Edit,
        }
    }

    /// Whether this aspect can be edited.
    pub fn edits(self) -> bool {
        self.presents(Self::Edit)
    }

    /// Whether this aspect draws a body. Both do: a configuration with no body has nothing to show.
    pub fn renders(self) -> bool {
        self.presents(Self::Render)
    }
}
