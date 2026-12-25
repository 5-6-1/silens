//! The one message channel: what the status bar shows and what `--cmd` reports.
//!
//! A message has a level, because a failure must reach the command line as a failure. Keeping two
//! fields (a transient hint and a persistent status) meant a failed save wrote the one the CLI never
//! read, and `--cmd save` answered `ok saved` while the file was untouched.

use crate::*;

/// How bad a message is: an error must make `--cmd` exit non-zero.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Level {
    Info,
    Error,
}

/// One message for the reader, with its level and when it appeared.
#[derive(Clone, Debug)]
pub(crate) struct Notice {
    pub(crate) level: Level,
    pub(crate) text: String,
}

impl App {
    pub(crate) fn notice_info(&mut self, text: impl Into<String>) {
        self.set_notice(Level::Info, text.into());
    }

    pub(crate) fn notice_error(&mut self, text: impl Into<String>) {
        self.set_notice(Level::Error, text.into());
    }

    fn set_notice(&mut self, level: Level, text: String) {
        // One write, two readers: the strip shows the last message, the log keeps them all.
        self.notices.push(level, text.clone());
        self.notice_at = std::time::Instant::now();
        self.notice = Some(Notice { level, text });
    }

    /// The message to show, if one is live.
    pub(crate) fn notice_text(&self) -> Option<&str> {
        self.notice.as_ref().map(|notice| notice.text.as_str())
    }

    pub(crate) fn notice_level(&self) -> Option<Level> {
        self.notice.as_ref().map(|notice| notice.level)
    }

    /// How long a message stays on the strip. The log keeps it afterwards, so nothing is lost.
    pub(crate) fn notice_life(&self) -> std::time::Duration {
        let level = self.notice_level().unwrap_or(Level::Info);
        life(level)
    }

    /// The message while it is still fresh; the strip is not a place things stay forever.
    pub(crate) fn live_notice(&self) -> Option<&str> {
        let notice = self.notice.as_ref()?;
        (self.notice_at.elapsed() < life(notice.level)).then_some(notice.text.as_str())
    }
}

/// A failure is worth reading twice, so it lingers longer than a confirmation.
pub(crate) fn life(level: Level) -> std::time::Duration {
    std::time::Duration::from_secs(match level {
        Level::Info => 8,
        Level::Error => 15,
    })
}
/// How a command answers: the notice's level decides success or failure.
///
/// A caller that got `ok` for a save that did not happen has no way to notice, so the level
/// is the protocol, not decoration.
pub(crate) fn answer_for(notice: Option<&Notice>) -> String {
    match notice {
        Some(Notice { level: Level::Error, text }) => format!("error: {text}\n"),
        Some(Notice { level: Level::Info, text }) => format!("ok {text}\n"),
        None => "ok\n".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_save_is_a_failure_on_the_command_line_too() {
        let failed = Notice { level: Level::Error, text: "保存失败：拒绝访问".to_owned() };
        assert_eq!(answer_for(Some(&failed)), "error: 保存失败：拒绝访问\n");
        let saved = Notice { level: Level::Info, text: "已保存".to_owned() };
        assert_eq!(answer_for(Some(&saved)), "ok 已保存\n");
        assert!(answer_for(None).starts_with("ok"));
    }
}
