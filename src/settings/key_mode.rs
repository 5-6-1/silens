//! Plain-key editing behaviour: typing text, or Helix's modal movement.

/// The second option is Helix's modal editing (`key.mode = helix`). Chords that carry Ctrl —
/// saving, finding, the menus — stay what they always were in both modes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum KeyMode {
    #[default]
    Normal,
    Helix,
}

impl KeyMode {
    pub(crate) fn parse(value: &str) -> Self {
        match value.trim() {
            "helix" => Self::Helix,
            _ => Self::Normal,
        }
    }
}
