//! Everything that was said, not just the line on screen.
//!
//! A message lives until the next one, which is right for a save's confirmation and wrong for
//! anything a reader might want to read again: "载入整篇失败：拒绝访问" appears for a moment and
//! then is gone with no way back. The log keeps the last fifty with their level and how long ago.

use std::collections::VecDeque;
use std::time::Instant;

use crate::app::notice::Level;
use crate::*;

/// How many messages are kept; older ones fall off the front.
const MAX: usize = 50;

pub(crate) struct Entry {
    pub(crate) level: Level,
    pub(crate) text: String,
    pub(crate) at: Instant,
}

#[derive(Default)]
pub(crate) struct NoticeLog {
    entries: VecDeque<Entry>,
    pub(crate) open: bool,
}

impl NoticeLog {
    pub(crate) fn push(&mut self, level: Level, text: String) {
        self.entries.push_back(Entry { level, text, at: Instant::now() });
        while self.entries.len() > MAX {
            self.entries.pop_front();
        }
    }

    pub(crate) fn clear(&mut self) {
        self.entries.clear();
    }

    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    /// Newest first: the reason to open the log is usually the thing that just happened.
    pub(crate) fn newest_first(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter().rev()
    }
}

impl App {
    /// A floating list of the recent messages, in the same shape as the outline panel.
    pub(crate) fn notice_panel(&mut self, ui: &egui::Ui, body: egui::Rect) {
        if !self.notices.open {
            return;
        }
        let width = 420.0_f32.min(body.width() * 0.6);
        let rect = egui::Rect::from_min_size(
            egui::pos2(body.right() - width - 12.0, body.top() + 8.0),
            egui::vec2(width, (body.height() - 40.0).max(120.0)),
        );
        // Same lesson as the read-only notice: `card` over a page is invisible. A lifted
        // surface plus a border reads as a floating panel on both themes.
        ui.painter().rect_filled(rect, 6.0, theme::hover());
        ui.painter().rect_filled(
            egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), 26.0)),
            6.0,
            theme::chrome(),
        );
        ui.painter().rect_stroke(
            rect,
            6.0,
            egui::Stroke::new(1.0, theme::border()),
            egui::StrokeKind::Inside,
        );
        let mut panel = egui::Ui::new(
            ui.ctx().clone(),
            egui::Id::unique("notice-panel"),
            egui::UiBuilder::new().max_rect(rect.shrink(6.0)),
        );
        panel.set_clip_rect(rect);
        let mut close = false;
        let mut clear = false;
        egui::ScrollArea::vertical().id_salt("notice-scroll").auto_shrink([false, false]).show(
            &mut panel,
            |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("消息 · {} 条", self.notices.len()))
                            .size(11.0)
                            .color(theme::text3()),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(egui::RichText::new("清空").size(10.5))
                                    .frame(false),
                            )
                            .clicked()
                        {
                            clear = true;
                        }
                        if ui
                            .add(
                                egui::Button::new(egui::RichText::new("×").size(11.0)).frame(false),
                            )
                            .on_hover_text("关闭")
                            .clicked()
                        {
                            close = true;
                        }
                    });
                });
                if self.notices.len() == 0 {
                    ui.label(egui::RichText::new("还没有消息").size(12.0).color(theme::text3()));
                }
                let now = Instant::now();
                for entry in self.notices.newest_first() {
                    let colour = match entry.level {
                        Level::Error => theme::error(),
                        Level::Info => theme::text2(),
                    };
                    let age = now.saturating_duration_since(entry.at);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(ago(age.as_secs()))
                                .size(10.0)
                                .color(theme::text3()),
                        );
                        ui.label(egui::RichText::new(&entry.text).size(12.0).color(colour));
                    });
                }
            },
        );
        if clear {
            self.notices.clear();
        }
        if close {
            self.notices.open = false;
        }
    }
}

/// "刚刚 / 12 秒 / 3 分钟" — coarse on purpose: the exact second is never the point.
fn ago(seconds: u64) -> String {
    match seconds {
        0..=5 => "刚刚".to_owned(),
        6..=59 => format!("{seconds} 秒"),
        60..=3599 => format!("{} 分钟", seconds / 60),
        _ => format!("{} 小时", seconds / 3600),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_log_keeps_the_newest_and_forgets_the_oldest() {
        let mut log = NoticeLog::default();
        for i in 0..(MAX + 5) {
            log.push(Level::Info, format!("消息 {i}"));
        }
        assert_eq!(log.len(), MAX);
        let newest = log.newest_first().next().expect("one entry");
        assert_eq!(newest.text, format!("消息 {}", MAX + 4));
        let oldest = log.newest_first().last().expect("one entry");
        assert_eq!(oldest.text, "消息 5", "the first five fell off");
    }

    #[test]
    fn clearing_leaves_nothing_to_read() {
        let mut log = NoticeLog::default();
        log.push(Level::Error, "保存失败".to_owned());
        assert_eq!(log.len(), 1);
        log.clear();
        assert_eq!(log.len(), 0);
        assert!(log.newest_first().next().is_none());
    }

    #[test]
    fn an_age_reads_as_words_not_milliseconds() {
        assert_eq!(ago(0), "刚刚");
        assert_eq!(ago(30), "30 秒");
        assert_eq!(ago(90), "1 分钟");
        assert_eq!(ago(7200), "2 小时");
    }
}
