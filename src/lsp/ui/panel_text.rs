//! Localized status labels and wrapping helpers for the language-services panel.

use crate::lsp::client::Status;

pub(super) fn status_key(status: Status) -> &'static str {
    match status {
        Status::Starting => "lsp-status-starting",
        Status::Indexing => "lsp-status-indexing",
        Status::Ready => "lsp-status-ready",
        Status::Failed => "lsp-status-failed",
    }
}

pub(super) fn severity_key(severity: u8) -> &'static str {
    match severity {
        0 | 1 => "lsp-severity-error",
        2 => "lsp-severity-warning",
        3 => "lsp-severity-info",
        _ => "lsp-severity-hint",
    }
}

/// Split a localized metadata line into its label and value. Labels must stay whole
/// even when the project or command is a long path with no break opportunities.
pub(super) fn split_detail(text: &str) -> Option<(String, &str)> {
    let at = text.find([':', '：'])?;
    let rest = &text[at..];
    let colon = rest.chars().next()?;
    let value = rest[colon.len_utf8()..].trim_start();
    let label =
        if colon == '：' { format!("{}：", &text[..at]) } else { format!("{}: ", &text[..at]) };
    Some((label, value))
}

pub(super) fn detail(ui: &mut egui::Ui, text: &str) {
    let Some((label, value)) = split_detail(text) else {
        ui.add(egui::Label::new(text).wrap());
        return;
    };
    ui.horizontal_top(|ui| {
        ui.add(
            egui::Label::new(egui::RichText::new(label).color(crate::theme::text2()))
                .wrap_mode(egui::TextWrapMode::Extend),
        );
        ui.add(egui::Label::new(value).wrap());
    });
}

/// Raw server output belongs to a failed service, not a healthy one that happens to warn.
pub(super) fn failure_log(status: Status, log: &[String]) -> Option<&str> {
    if status != Status::Failed {
        return None;
    }
    log.iter().rev().find(|line| !line.trim().is_empty()).map(String::as_str)
}
