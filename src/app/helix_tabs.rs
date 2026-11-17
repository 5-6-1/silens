//! `gn` and `gp`: hx's `goto_next_buffer` / `goto_previous_buffer`.
//!
//! The translator only sees the document, and buffers are tabs owned by the window, so the
//! request waits here until the frame that owns the app collects it — the same shape the colon
//! line uses for its commands.
use egui::Id;

fn request_id() -> Id {
    Id::unique("just-open/helix-tab")
}

/// Parks the switch the keys asked for.
pub(crate) fn request(ctx: &egui::Context, forward: bool) {
    ctx.data_mut(|data| data.insert_temp(request_id(), forward));
}

/// Takes the parked switch, once.
pub(crate) fn take(ctx: &egui::Context) -> Option<bool> {
    ctx.data_mut(|data| data.remove_temp::<bool>(request_id()))
}

#[cfg(test)]
#[path = "helix_tabs_tests.rs"]
mod tests;
