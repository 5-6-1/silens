//! `z c` / `z o` / `z a` / `z M` / `z R`: hx's fold keys.
//!
//! The translator sees the document, but a fold is kept beside it in the tab's view state, so the
//! request waits here until the frame that owns the tab collects it — the same shape `gn` / `gp`
//! uses for buffers (`helix_tabs.rs`).
use egui::Id;

use crate::app::edit::folds::FoldOp;
use crate::configure::plain::keys::helix_apply::Done;
use crate::configure::plain::keys::helix_step::Step;

fn request_id() -> Id {
    Id::unique("just-open/helix-fold")
}

/// Parks the fold the keys asked for.
pub(crate) fn request(ctx: &egui::Context, op: FoldOp) {
    ctx.data_mut(|data| data.insert_temp(request_id(), op));
}

/// Takes the parked fold, once.
pub(crate) fn take(ctx: &egui::Context) -> Option<FoldOp> {
    ctx.data_mut(|data| data.remove_temp::<FoldOp>(request_id()))
}

/// The steps the window carries out itself, before the document ever sees them.
///
/// `z j` / `z k` move the view and the `z` fold keys move the folds; neither touches the text, so
/// they are spent here and the document is left alone. `None` means "not mine, pass it on".
pub(crate) fn window_step(ctx: &egui::Context, step: Step) -> Option<Done> {
    match step {
        Step::ScrollView(rows) => {
            if rows != 0 {
                crate::app::view::viewer_scroll::ask(ctx, rows as f32);
                ctx.request_repaint();
            }
            Some(Done::default())
        }
        Step::Fold(op) => {
            request(ctx, op);
            ctx.request_repaint();
            Some(Done::default())
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "helix_fold_tests.rs"]
mod tests;
