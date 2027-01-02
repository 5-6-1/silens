//! Colour: the palette, the packs that fill it, and the knobs that bend it.
//!
//! The palette model lives in the nested `theme` module; this group also exposes the catalog and
//! pack modules and re-exports the model's public names so `crate::theme::...` keeps resolving.

#[path = "catalog/pack.rs"]
pub(crate) mod pack;
pub(crate) mod popup_metrics;
#[path = "catalog/theme_brightness.rs"]
pub(crate) mod theme_brightness;
#[path = "catalog/theme_builtin.rs"]
pub(crate) mod theme_builtin;

/// The palette itself keeps the group's name: `theme::theme` is "the theme model".
#[allow(clippy::module_inception)]
pub(crate) mod theme;

#[cfg(feature = "cpui")]
pub(crate) mod cpui_palette;

/// `crate::theme` used to be the file `theme.rs`, so its names must keep resolving from here.
pub(crate) use self::theme::*;
