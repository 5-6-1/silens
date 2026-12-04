//! The source column beside a rendered page.
//!
//! A page configuration draws something other than the bytes; this column draws the bytes, so a
//! reader can check a mark without leaving the page. It takes its width out of the body, exactly as
//! the outline column does — a card over the text would hide the very line being compared.
//!
//! The bytes themselves are drawn — and typed into — by the shared viewer, with the caches the
//! tab keeps for this column in `crate::app::edit::pane::Pane`.

/// The share of the body the source column asks for, and the window in which it lives.
pub(crate) const SHARE: f32 = 0.42;
/// Below this the code is not readable, so the column never asks for less.
pub(crate) const MIN_WIDTH: f32 = 260.0;
/// Above this it stops taking more: a wider column only stretches lines out of the reader's reach.
pub(crate) const MAX_WIDTH: f32 = 520.0;
/// The width the reader dragged the column to, or the share a fresh column gets.
///
/// A dragged width is remembered as is (clamped to the same bounds) so that the divider does not
/// spring back the moment it is released.
pub(crate) fn width_from(total: f32, picked: Option<f32>) -> f32 {
    match picked {
        Some(width) => width.clamp(MIN_WIDTH, MAX_WIDTH.min(total * 0.7)),
        None => width(total),
    }
}

pub(crate) fn width(total: f32) -> f32 {
    (total * SHARE).clamp(MIN_WIDTH, MAX_WIDTH).min((total * 0.55).max(0.0))
}

/// Whether the reader asked for the source beside the page.
///
/// Published by the shell each frame (it is a window-level switch, not a page-level one), so a
/// page drawn in a test — where nobody published anything — simply has no source column.
pub(crate) fn publish(ctx: &egui::Context, wanted: bool) {
    ctx.data_mut(|data| data.insert_temp(id(), wanted));
}

pub(crate) fn wanted(ctx: &egui::Context) -> bool {
    ctx.data_mut(|data| data.get_temp::<bool>(id()).unwrap_or(false))
}

fn id() -> egui::Id {
    egui::Id::unique("just-open/compare")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_column_never_takes_more_than_half_the_page() {
        assert_eq!(width(600.0), MIN_WIDTH, "a narrow body still gets the least readable width");
        assert!((width(1200.0) - 504.0).abs() < 0.01);
        assert_eq!(width(4000.0), MAX_WIDTH, "a wide body stops at the cap");
    }
}
