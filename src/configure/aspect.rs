//! Which side a configuration belongs to.

/// Which side a configuration belongs to: a property of the configuration, not of the
/// window. `纯文本` is how you *edit*, `Markdown` how you *read*; a type with no renderer
/// has no render side at all.
///
/// [`Aspect::Both`] is for a type that presents both at once — Markdown's page *is* its editing
/// surface, so one configuration owns it instead of splitting the truth between a renderer and
/// another name that would edit the same bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aspect {
    Render,
    Edit,
    Both,
}
impl Aspect {
    /// The name shown in the interface.
    pub fn label(self) -> &'static str {
        match self {
            Self::Render => "只读",
            Self::Edit => "编辑",
            // A type that presents both is still *one* editing surface: the page and the bytes are
            // the same document, so the name the reader picks reads as 编辑, not as two things.
            Self::Both => "编辑",
        }
    }

    /// Whether a configuration of this aspect can present the given side.
    pub fn presents(self, side: Aspect) -> bool {
        match side {
            Self::Render => matches!(self, Self::Render | Self::Both),
            Self::Edit => matches!(self, Self::Edit | Self::Both),
            // A side that is itself "both" is never asked for; asking anyway must not match
            // everything, or a stored pick would win on any slide.
            Self::Both => self == Self::Both,
        }
    }

    /// Whether this aspect can draw the text in place (the edit side exists).
    pub fn edits(self) -> bool {
        self.presents(Self::Edit)
    }

    /// Whether this aspect can render a page (the render side exists).
    pub fn renders(self) -> bool {
        self.presents(Self::Render)
    }
}
