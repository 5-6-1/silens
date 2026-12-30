//! Shared spacing for floating editor cards.
//!
//! Built-in completion, language-popup lists, and hover cards sit above the same text surface.
//! Keeping one set of padding and rhythm values stops each card from inventing its own density.

/// Horizontal inner padding of a floating card, in points.
pub(crate) const PAD_X: f32 = 10.0;

/// Vertical inner padding of a floating card, in points.
pub(crate) const PAD_Y: f32 = 8.0;

/// Height of one built-in completion row, in points.
pub(crate) const ROW_H: f32 = 24.0;

/// Height of a completion card's source/trigger header, in points.
pub(crate) const HEADER_H: f32 = 18.0;

/// Gap between a row's edge and its text, in points.
pub(crate) const ITEM_GAP: f32 = 8.0;

/// Width of a completion card, shared by the built-in list and LSP completion rows.
pub(crate) const COMPLETION_W: f32 = 360.0;

/// Width of the wider language popup used for locations and code actions.
pub(crate) const WIDE_W: f32 = 560.0;

/// Narrowest signature card, in points.
pub(crate) const SIGNATURE_MIN_W: f32 = 260.0;

/// Hover cards grow with their content between these two widths, in points.
pub(crate) const HOVER_MIN_W: f32 = 260.0;
pub(crate) const HOVER_MAX_W: f32 = 380.0;

/// Tallest hover content viewport before it scrolls, in points.
pub(crate) const HOVER_MAX_H: f32 = 400.0;

/// Inner width of a right-click context menu, in points.
pub(crate) const CONTEXT_W: f32 = 152.0;

/// Maximum visible height of a scrolled popup list, in points.
pub(crate) const LIST_MAX_H: f32 = 280.0;

/// Vertical gap between rows of a scrolled language popup list, in points.
pub(crate) const LIST_ROW_GAP: f32 = 4.0;
