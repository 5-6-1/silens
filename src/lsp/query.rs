//! Read-only views over the host: snapshots, tab text and the status label.

use super::{DOC_LIMIT, LspHost, Snapshot, Status, config};
use crate::i18n::{Val, t, tf};
use std::path::{Path, PathBuf};

/// A one-resource snapshot of the active tab, with its project and configured command.
pub(crate) fn active_snapshot(app: &crate::App) -> Option<Snapshot> {
    let index = app.active;
    let path = app.file_path_of(index)?;
    snapshot_for(app, index, path)
}

pub(crate) fn snapshot_for(app: &crate::App, index: usize, path: PathBuf) -> Option<Snapshot> {
    let language = config::language_of(&path)?.to_owned();
    let doc = app.state.get(index)?.edit.editor.as_ref()?;
    if doc.len() > DOC_LIMIT || !app.editable() && index == app.active {
        return None;
    }
    let root = config::project_root(&path);
    let command = app.lsp.config.command(&language)?;
    let _ = (index, path);
    Some(Snapshot { root, language, command })
}

pub(crate) fn text_of(app: &crate::App, index: usize) -> Option<String> {
    let doc = app.state.get(index)?.edit.editor.as_ref()?;
    (doc.len() <= DOC_LIMIT).then(|| doc.text().into_owned())
}

pub(crate) fn hash_text(text: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

/// How much attention the language-services entry in the status strip should draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StatusTone {
    Quiet,
    Active,
    Error,
}

#[derive(Clone, Debug)]
pub(crate) struct StatusView {
    pub(crate) label: String,
    pub(crate) tone: StatusTone,
}

/// The localized status strip label and its tone.
pub(crate) fn status_view(host: &LspHost, path: Option<&Path>) -> Option<StatusView> {
    if !host.config.enabled {
        return None;
    }
    let view = |label: String, tone: StatusTone| Some(StatusView { label, tone });
    let Some(path) = path else { return view(t("lsp-status-on"), StatusTone::Quiet) };
    let Some(language) = config::language_of(path) else {
        return view(t("lsp-status-on"), StatusTone::Quiet);
    };
    if let Some(failure) = host.failed_starts.iter().find(|failure| {
        failure.root == config::project_root(path)
            && failure.language == language
            && host.config.command(language).is_some_and(|command| command == failure.command)
    }) {
        return view(
            format!("{} · {}", failure.language, t("lsp-status-could-not-start")),
            StatusTone::Error,
        );
    }
    let Some(client) = host.active_status(Some(path)) else {
        let root = config::project_root(path);
        if host.is_stopped(&root, language) {
            return view(format!("{language} · {}", t("lsp-status-stopped")), StatusTone::Quiet);
        }
        if let Some(command) = host.config.command(language)
            && host.config.is_approved(&root, language, &command)
        {
            return view(format!("{language} · {}", t("lsp-status-starting")), StatusTone::Active);
        }
        return view(
            format!("{language} · {}", t("lsp-status-needs-approval")),
            StatusTone::Active,
        );
    };
    let (errors, warnings) = host.counts(path);
    let label = match client.status {
        Status::Starting => format!("{} · {}", client.language, t("lsp-status-starting")),
        Status::Indexing => {
            let progress = if client.message.trim().is_empty() {
                t("lsp-status-indexing")
            } else {
                client.message.clone()
            };
            let seconds = client.busy_since.map_or(0, |since| since.elapsed().as_secs());
            format!("{} · {progress} · {seconds}s", client.command)
        }
        Status::Ready if errors + warnings == 0 => {
            format!("{} · {}", client.language, t("lsp-status-ready"))
        }
        Status::Ready => format!(
            "{} · {}",
            client.language,
            tf(
                "lsp-status-counts",
                &[("errors", Val::Num(errors as f64)), ("warnings", Val::Num(warnings as f64))]
            )
        ),
        Status::Failed => format!("{} · {}", client.language, t("lsp-status-failed")),
    };
    let tone = if errors > 0 || client.status == Status::Failed {
        StatusTone::Error
    } else {
        StatusTone::Active
    };
    view(label, tone)
}
