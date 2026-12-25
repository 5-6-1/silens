//! Colour: the palette, the packs that fill it, and the knobs that bend it.
//!
//! The group re-exports its parent so a file here keeps saying `super::snapshot`, and the parent
//! re-exports the group so the rest of the crate keeps its old names (`crate::theme`).

#[path = "catalog/pack.rs"]
pub(crate) mod pack;
#[path = "catalog/theme_brightness.rs"]
pub(crate) mod theme_brightness;
#[path = "catalog/theme_builtin.rs"]
pub(crate) mod theme_builtin;

/// The palette itself keeps the group's name: `theme::theme` is "the theme model".
#[allow(clippy::module_inception)]
pub(crate) mod theme;

/// `crate::theme` used to be the file `theme.rs`, so its names must keep resolving from here.
pub(crate) use self::theme::*;
