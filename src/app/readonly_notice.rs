//! The read-only notice: one small grey chip in the menu bar, then gone.
//!
//! A big file opens read-only because loading it whole is what makes the window stop feeling
//! instant. That used to be invisible until the reader noticed typing did nothing, and the only
//! explanation lived in the configuration picker. The notice sits next to the configuration badge —
//! the thing it is explaining — and then gets out of the way: it fades after a couple of seconds,
//! and a click or a key dismisses it sooner.

use crate::*;

/// How long the chip stays before it fades out.
///
/// `JUST_OPEN_NOTICE_MS` stretches it for a screenshot; without the variable it is 2.6 s.
fn linger() -> std::time::Duration {
    let ms = std::env::var("JUST_OPEN_NOTICE_MS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(2600u64);
    std::time::Duration::from_millis(ms)
}

/// The fade at the end of the linger, in seconds.
const FADE: f32 = 0.5;

impl App {
    /// Note that this tab opened read-only, once per tab.
    fn notice_first_read_only(&mut self) {
        let Some(doc) = self.tabs.get(self.active) else {
            return;
        };
        if !CONFIGURES[self.resolved_config()].read_only() || doc.size() < crate::READ_ONLY_BYTES {
            return;
        }
        if self.notice_shown.insert(self.active) {
            self.notice = Some((self.active, std::time::Instant::now()));
        }
    }

    /// Draw the notice in the menu bar, right before the configuration badge.
    pub(crate) fn readonly_notice(&mut self, ui: &mut egui::Ui) {
        self.notice_first_read_only();
        let Some((tab, since)) = self.notice else {
            return;
        };
        if tab != self.active {
            self.notice = None;
            return;
        }
        let linger = linger();
        let elapsed = since.elapsed();
        if elapsed >= linger {
            self.notice = None;
            return;
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(80));
        let left = linger.saturating_sub(elapsed).as_secs_f32();
        let alpha = (left / FADE).clamp(0.05, 1.0);
        let Some(doc) = self.tabs.get(self.active) else {
            return;
        };
        let megabytes = doc.size() as f64 / 1_048_576.0;
        let text = format!("大文件（{megabytes:.0} MB）以只读方式打开 · 需要编辑请点右侧配置");
        // Grey, not accent: it is a footnote about the badge beside it, not a call to action.
        egui::Frame::new()
            .fill(theme::hover().gamma_multiply(alpha))
            .corner_radius(theme::radius_sm())
            .inner_margin(egui::Margin::symmetric(7, 2))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(text)
                        .size(12.0)
                        .color(theme::text2().gamma_multiply(alpha)),
                );
            });
        // A click anywhere, or a key press, is the reader saying "seen it". Pointer *movement*
        // must not count: a moving mouse would dismiss the notice before it was ever read.
        let clicked = ui.input(|input| input.pointer.any_click());
        let keyed = ui.input(|input| {
            input.events.iter().any(|event| matches!(event, egui::Event::Key { pressed: true, .. }))
        });
        if clicked || keyed {
            self.notice = None;
        }
    }
}
