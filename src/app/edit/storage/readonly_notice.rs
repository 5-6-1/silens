//! The read-only notice: one small grey chip in the menu bar, then gone.
//!
//! A big file opens read-only because loading it whole is what makes the window stop feeling
//! instant. That used to be invisible until the reader noticed typing did nothing, and the only
//! explanation lived in the configuration picker. The notice sits next to the configuration badge —
//! the thing it is explaining — and then gets out of the way: it fades after a couple of seconds,
//! and a click or a key dismisses it sooner.

use crate::i18n::{self, Val};
use crate::*;

/// How long the chip stays before it fades out.
///
/// `SILENS_NOTICE_MS` stretches it for a screenshot; without the variable it is 2.6 s.
fn linger() -> std::time::Duration {
    let ms = std::env::var("SILENS_NOTICE_MS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(2600u64);
    std::time::Duration::from_millis(ms)
}

/// The fade at the end of the linger, in seconds.
const FADE: f32 = 0.5;

impl App {
    /// A key was refused: say why, in the place the reader will look for the answer.
    pub(crate) fn say_read_only(&mut self) {
        let reason = self.read_only_reason();
        self.notice_info(i18n::tf("readonly-refused", &[("reason", Val::Str(reason))]));
    }

    /// Why this tab refuses input, in words that hold for the file in front of the reader.
    ///
    /// The strip used to call every read-only tab a big file — a 24-byte log came out as
    /// 「大文件（0 MB）」.
    pub(crate) fn read_only_reason(&self) -> String {
        let guarded = self
            .state
            .get(self.active)
            .is_some_and(|state| state.file.forced_read_only == ForcedReadOnly::Large);
        if guarded { i18n::t("readonly-big") } else { i18n::t("readonly-view") }
    }

    /// Note that this tab opened read-only, once per tab.
    fn notice_first_read_only(&mut self) {
        let Some(state) = self.state.get(self.active) else {
            return;
        };
        if state.file.forced_read_only != ForcedReadOnly::Large {
            return;
        }
        if self.notice_shown.insert(self.active) {
            self.chip = Some((self.active, std::time::Instant::now()));
        }
    }

    /// Draw the notice in the menu bar, right before the configuration badge.
    pub(crate) fn readonly_notice(&mut self, ui: &mut egui::Ui) {
        self.notice_first_read_only();
        let Some((tab, since)) = self.chip else {
            return;
        };
        if tab != self.active {
            self.chip = None;
            return;
        }
        let linger = linger();
        let elapsed = since.elapsed();
        if elapsed >= linger {
            self.chip = None;
            return;
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(80));
        let left = linger.saturating_sub(elapsed).as_secs_f32();
        let alpha = (left / FADE).clamp(0.05, 1.0);
        let Some(doc) = self.tabs.get(self.active) else {
            return;
        };
        let megabytes = doc.size() as f64 / 1_048_576.0;
        let text =
            i18n::tf("readonly-big-chip", &[("megabytes", Val::Str(format!("{megabytes:.1}")))]);
        // Grey, not accent: it is a footnote about the badge beside it, not a call to action.
        theme::chip()
            .fill(theme::hover().gamma_multiply(alpha))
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
        let facts = crate::configure::input_facts::InputFacts::capture(ui.ctx());
        let clicked = facts.pointer_any_click();
        let keyed = facts.any_event(|event| {
            matches!(event, crate::configure::input::InputEvent::Key { pressed: true, .. })
        });
        if clicked || keyed {
            self.chip = None;
        }
    }
}

#[cfg(test)]
mod readonly_tests {
    /// A small file made read-only by its own parameter is read-only, but it is not a big file.
    #[test]
    fn a_small_file_is_not_called_big() {
        let dir = std::env::temp_dir().join("silens-readonly-small");
        std::fs::create_dir_all(&dir).expect("temp directory");
        let path = dir.join("app.log");
        std::fs::write(&path, "one line\n").expect("fixture");
        let mut app = crate::App::new();
        app.open(path);
        app.set_parameter("readonly", 1.0);
        let facts = app.facts_text();
        assert!(facts.contains("只读"), "the facts still say read-only: {facts}");
        assert!(!facts.contains("大文件"), "a 9-byte file is not large: {facts}");
        assert_eq!(
            app.read_only_reason(),
            crate::i18n::render_in(crate::i18n::Locale::ZhHans, "readonly-view", &[])
                .expect("the key")
        );
    }
}
