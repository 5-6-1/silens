//! The read-only notice: one faint line in the middle of the page, then gone.
//!
//! A big file opens read-only because loading it whole is what makes the window stop feeling
//! instant. That used to be invisible until the reader noticed typing did nothing, and the only
//! explanation lived in the configuration picker. This says it once, where the eye already is, and
//! then gets out of the way: it fades after a couple of seconds, and any click or key dismisses it.

use crate::*;

/// How long the notice stays before it fades out.
///
/// `JUST_OPEN_NOTICE_MS` stretches it for a screenshot; without the variable it is 2.6 s.
fn linger() -> std::time::Duration {
    let ms = std::env::var("JUST_OPEN_NOTICE_MS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(2600u64);
    std::time::Duration::from_millis(ms)
}
/// The fade itself, at the end of `LINGER`.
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

    /// Draw the notice, if it is still due.
    ///
    /// Centred, small, and faint: it is a note in the margin of the page, not a dialog. Nothing is
    /// clickable on it — the configuration badge is where the choice lives, and a half-visible
    /// button would be a worse answer than a sentence.
    pub(crate) fn readonly_notice(&mut self, ui: &mut egui::Ui, body: egui::Rect) {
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
        let alpha = (left / FADE).min(1.0);
        let Some(doc) = self.tabs.get(self.active) else {
            return;
        };
        let megabytes = doc.size() as f64 / 1_048_576.0;
        let text = format!("大文件（{megabytes:.0} MB）以只读方式打开 · 需要编辑请点右上角配置");
        let font = egui::FontId::proportional(12.5);
        let galley = ui.painter().layout_no_wrap(text, font, theme::text());
        let pad = egui::vec2(14.0, 7.0);
        let size = galley.size() + pad * 2.0;
        let centre = egui::pos2(body.center().x, body.top() + body.height() * 0.32);
        let rect = egui::Rect::from_center_size(centre, size);

        let painter = ui.painter();
        // `card` on a white page *is* white; a notice must be noticed. A tinted pill with the
        // body's text colour reads on the light and the dark theme alike.
        painter.rect_filled(rect, 6.0, theme::accent_soft().gamma_multiply(alpha.max(0.05)));
        painter.galley(rect.min + pad, galley, theme::text().gamma_multiply(alpha.max(0.05)));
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
