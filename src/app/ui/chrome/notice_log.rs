//! Everything that was said, not just the line on screen.
//!
//! A message lives until the next one, which is right for a save's confirmation and wrong for
//! anything a reader might want to read again: "载入整篇失败：拒绝访问" appears for a moment and
//! then is gone with no way back. The log keeps the last fifty with their level and how long ago.

use std::collections::VecDeque;
use std::time::Instant;

use crate::app::notice::Level;
use crate::*;

use super::outline_panel::panel;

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
    /// A floating list of the recent messages, in the same card as the outline panel.
    pub(crate) fn notice_panel(&mut self, ui: &egui::Ui, body: egui::Rect) {
        if !self.notices.open {
            return;
        }
        // Wide enough that a save path fits whole: the log exists to be read again, and the
        // thing it most often has to say is where a file went or why it did not.
        // The height is measured against the window, not the text column: a card whose height came
        // from the body was four rows tall on any window. The top still starts under the toolbar,
        // where the body column begins, so the card never covers the menus it was opened from.
        let room = ui.ctx().content_rect();
        let width = 480.0_f32.min(room.width() * 0.7);
        let top = body.top() + 8.0;
        let rect = egui::Rect::from_min_size(
            egui::pos2(room.right() - width - 12.0, top),
            egui::vec2(width, (room.bottom() - top - 48.0).max(160.0)),
        );
        let title =
            i18n::tf("notices-title", &[("count", i18n::Val::Num(self.notices.len() as f64))]);
        let now = Instant::now();
        // Answered after the card is drawn: a copy is a fact about the row that was clicked, and
        // pushing the confirmation while the list is being walked would show it inside itself.
        let mut copy: Option<String> = None;
        let clear = i18n::t("notice-clear");
        let reply = panel(ui, "notice-panel", rect, &title, &[clear.as_str()], |ui| {
            if self.notices.len() == 0 {
                ui.label(
                    egui::RichText::new(i18n::t("notice-empty")).size(12.0).color(theme::text3()),
                );
            }
            for entry in self.notices.newest_first() {
                let age = ago(now.saturating_duration_since(entry.at).as_secs());
                if notice_row(ui, entry, &age) {
                    copy = Some(entry.text.clone());
                }
            }
        });
        if let Some(text) = copy {
            ui.ctx().copy_text(text);
            self.notice_info(i18n::t("notice-copied"));
        }
        if reply.action == Some(0) {
            self.notices.clear();
        }
        if reply.close {
            self.notices.open = false;
        }
    }
}

/// One message: its level spelled out, its words readable whole, its age on the right.
///
/// A row used to be the same grey line for both levels, cut off at the card's edge with no way to
/// read or keep the rest — which is why the log was less useful than the command line that wrote
/// the message. The level is a word, not only a colour: colour alone fails for a reader who cannot
/// tell these two greys apart, and "保存失败" is the one thing that must never be mistaken for a
/// confirmation. A double click copies the whole message.
fn notice_row(ui: &mut egui::Ui, entry: &Entry, age: &str) -> bool {
    let (level_text, level_colour) = match entry.level {
        Level::Error => (i18n::t("notice-level-error"), theme::error()),
        Level::Info => (i18n::t("notice-level-info"), theme::text2()),
    };
    let size = egui::vec2(ui.available_width(), 21.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.rect_contains_pointer(rect) {
        theme::paint_chip(ui.painter(), rect, theme::hover());
    }
    // Two grey columns and one sentence: the age says when, the word says how bad, and the word's
    // colour is the only colour on the row. A wash behind the word was a third grey saying less.
    ui.painter().text(
        egui::pos2(rect.left() + 6.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        age,
        egui::FontId::proportional(10.5),
        theme::text3(),
    );
    ui.painter().text(
        egui::pos2(rect.right() - 6.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        level_text,
        egui::FontId::proportional(10.5),
        level_colour,
    );
    let room = egui::Rect::from_min_max(
        egui::pos2(rect.left() + 52.0, rect.top()),
        egui::pos2(rect.right() - 34.0, rect.bottom()),
    );
    let font = egui::FontId::proportional(12.5);
    let wide = ui.painter().layout_no_wrap(entry.text.clone(), font.clone(), level_colour).size().x;
    // Painted rather than given to a label: a label over the row takes the right click for its own
    // selection, so the row's menu never opened where the words are — which is everywhere the
    // reader would try it.
    let ink = if entry.level == Level::Error { level_colour } else { theme::text() };
    ui.painter().with_clip_rect(room).text(
        room.left_center(),
        egui::Align2::LEFT_CENTER,
        &entry.text,
        font,
        ink,
    );
    // Copying is what a log is for. A path too long for the card is the common case, and the tooltip
    // is the only place its tail can be read without widening the card over the text.
    let text = entry.text.clone();
    let mut copied = false;
    let response = if wide > room.width() { response.on_hover_text(&entry.text) } else { response };
    response.context_menu(|ui| {
        ui.label(egui::RichText::new(&text).size(12.0).color(theme::text2()));
        if ui.button(i18n::t("notice-copy-one")).clicked() {
            ui.ctx().copy_text(text.clone());
            ui.close();
            copied = true;
        }
    });
    copied
}

/// "刚刚 / 12 秒 / 3 分钟" — coarse on purpose: the exact second is never the point.
fn ago(seconds: u64) -> String {
    let (key, count) = match seconds {
        0..=5 => return i18n::t("notice-ago-now"),
        6..=59 => ("notice-ago-seconds", seconds),
        60..=3599 => ("notice-ago-minutes", seconds / 60),
        _ => ("notice-ago-hours", seconds / 3600),
    };
    i18n::tf(key, &[("count", i18n::Val::Num(count as f64))])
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
        // The age is a sentence now, so it is read in one language and checked in one: the
        // catalogue decides the words, and the plural form is what a test can pin.
        assert_eq!(
            crate::i18n::render_in(
                crate::i18n::Locale::En,
                "notice-ago-seconds",
                &[("count", crate::i18n::Val::Num(1.0))]
            )
            .as_deref(),
            Some("1 second ago")
        );
        assert_eq!(
            crate::i18n::render_in(
                crate::i18n::Locale::En,
                "notice-ago-seconds",
                &[("count", crate::i18n::Val::Num(30.0))]
            )
            .as_deref(),
            Some("30 seconds ago")
        );
        assert_eq!(
            crate::i18n::render_in(
                crate::i18n::Locale::ZhHans,
                "notice-ago-minutes",
                &[("count", crate::i18n::Val::Num(1.0))]
            )
            .as_deref(),
            Some("1 分钟前")
        );
    }
}
