//! Track the server's `$/progress` tokens so the status names what it is actually doing.

use super::{LspHost, client};
use serde_json::Value;
use std::time::Instant;

/// Keep the detail short enough for the status strip.
const DETAIL_LIMIT: usize = 44;

/// One active progress token as the server last reported it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Progress {
    pub(crate) token: String,
    pub(crate) title: String,
    /// The server's own phase detail, which moves between files and crates while it works.
    pub(crate) detail: String,
    pub(crate) percentage: Option<u64>,
}

impl Progress {
    /// The text shown while this token is the latest one reported.
    ///
    /// The detail outranks the percentage: a whole-percent value can sit still through most of
    /// a long phase (`Roots Scanned 93%`) while the server's detail keeps moving (`14/15`).
    pub(crate) fn text(&self) -> String {
        let detail = compact_detail(&self.detail);
        let body = if detail.is_empty() {
            self.percentage.map(|percentage| format!("{percentage}%"))
        } else {
            Some(detail)
        };
        match (self.title.trim(), body) {
            ("", Some(body)) => body,
            ("", None) => String::new(),
            (title, Some(body)) => format!("{title} {body}"),
            (title, None) => title.to_owned(),
        }
    }
}

pub(super) fn progress(host: &mut LspHost, index: usize, params: &Value) {
    let value = params.get("value");
    let kind = value.and_then(|v| v.get("kind")).and_then(Value::as_str).unwrap_or("");
    let token = match params.get("token") {
        Some(Value::String(text)) => text.clone(),
        Some(other) => other.to_string(),
        None => String::new(),
    };
    let client = &mut host.clients[index];
    match kind {
        "begin" | "report" => {
            let prior = client
                .progress
                .iter()
                .position(|item| item.token == token)
                .map(|at| client.progress.remove(at));
            // A new begin restarts the token; a report only changes what it carries.
            let mut entry = match (kind, prior) {
                ("report", Some(prior)) => prior,
                _ => Progress {
                    token,
                    title: String::new(),
                    detail: String::new(),
                    percentage: None,
                },
            };
            if let Some(text) = value.and_then(|v| v.get("title")).and_then(Value::as_str) {
                entry.title = text.to_owned();
            }
            if let Some(text) = value.and_then(|v| v.get("message")).and_then(Value::as_str) {
                entry.detail = text.to_owned();
            }
            if let Some(percentage) = value.and_then(|v| v.get("percentage")) {
                entry.percentage = percentage.as_u64();
            }
            let text = entry.text();
            client.progress.push(entry);
            if client.status != client::Status::Failed {
                client.message = text;
                client.busy_since.get_or_insert_with(Instant::now);
                client.status = client::Status::Indexing;
            }
        }
        "end" => {
            client.progress.retain(|item| item.token != token);
            if client.status == client::Status::Failed {
                return;
            }
            client.status = if client.progress.is_empty() {
                client::Status::Ready
            } else {
                client::Status::Indexing
            };
            if client.progress.is_empty() {
                client.busy_since = None;
            }
            client.message = client.progress.last().map(Progress::text).unwrap_or_default();
        }
        _ => {}
    }
}

/// Collapse whitespace, reduce a trailing absolute path to its file name
/// (`14/15: D:\...\backtrace.rs` -> `14/15: backtrace.rs`) and cut what is still long.
fn compact_detail(detail: &str) -> String {
    let flat = detail.split_whitespace().collect::<Vec<_>>().join(" ");
    let shortened = match flat.split_once(": ") {
        Some((head, tail)) if tail.contains(['/', '\\']) => {
            let name =
                tail.rsplit(['/', '\\']).next().filter(|name| !name.is_empty()).unwrap_or(tail);
            format!("{head}: {name}")
        }
        _ => flat,
    };
    if shortened.chars().count() <= DETAIL_LIMIT {
        return shortened;
    }
    let mut cut = shortened.chars().take(DETAIL_LIMIT - 1).collect::<String>();
    cut.push('…');
    cut
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lsp::client::Client;
    use serde_json::json;
    use std::time::Duration;

    #[cfg(windows)]
    const IDLE: &str = "cmd /C more";
    #[cfg(not(windows))]
    const IDLE: &str = "cat";

    fn host_with_client() -> LspHost {
        let mut host = LspHost::default();
        let client = Client::spawn(std::env::temp_dir().as_path(), "rust", IDLE).expect("helper");
        host.clients.push(client);
        host
    }

    #[test]
    fn a_whole_percentage_never_hides_the_servers_detail() {
        let mut host = host_with_client();
        progress(
            &mut host,
            0,
            &json!({"token": "1", "value": {"kind": "begin", "title": "Roots Scanned", "message": r"0/15: D:\rust\src\lib.rs", "percentage": 0}}),
        );
        assert_eq!(host.clients[0].message, "Roots Scanned 0/15: lib.rs");
        progress(
            &mut host,
            0,
            &json!({"token": "1", "value": {"kind": "report", "message": r"14/15: D:\rust\library\std\src\backtrace.rs", "percentage": 93}}),
        );
        assert_eq!(host.clients[0].message, "Roots Scanned 14/15: backtrace.rs");
        assert!(!host.clients[0].message.contains("93"));
        assert_eq!(host.clients[0].status, client::Status::Indexing);
    }

    #[test]
    fn a_report_without_a_detail_keeps_it_and_the_percentage_is_the_fallback() {
        let mut host = host_with_client();
        progress(
            &mut host,
            0,
            &json!({"token": "2", "value": {"kind": "begin", "title": "Scanning", "percentage": 40}}),
        );
        assert_eq!(host.clients[0].message, "Scanning 40%");
        progress(
            &mut host,
            0,
            &json!({"token": "2", "value": {"kind": "report", "message": "1/8", "percentage": 50}}),
        );
        assert_eq!(host.clients[0].message, "Scanning 1/8");
        progress(
            &mut host,
            0,
            &json!({"token": "2", "value": {"kind": "report", "percentage": 80}}),
        );
        assert_eq!(host.clients[0].message, "Scanning 1/8");
    }

    #[test]
    fn several_tokens_show_the_latest_update_and_fall_back_when_one_ends() {
        let mut host = host_with_client();
        progress(
            &mut host,
            0,
            &json!({"token": "fetch", "value": {"kind": "begin", "title": "Fetching"}}),
        );
        progress(
            &mut host,
            0,
            &json!({"token": "index", "value": {"kind": "begin", "title": "Indexing", "message": "5/21 (core)", "percentage": 23}}),
        );
        assert_eq!(host.clients[0].message, "Indexing 5/21 (core)");
        progress(
            &mut host,
            0,
            &json!({"token": "fetch", "value": {"kind": "report", "message": "cargo metadata"}}),
        );
        assert_eq!(host.clients[0].message, "Fetching cargo metadata");
        progress(&mut host, 0, &json!({"token": "fetch", "value": {"kind": "end"}}));
        assert_eq!(host.clients[0].message, "Indexing 5/21 (core)");
        assert_eq!(host.clients[0].status, client::Status::Indexing);
        assert!(host.clients[0].busy_since.is_some());
        progress(&mut host, 0, &json!({"token": "index", "value": {"kind": "end"}}));
        assert_eq!(host.clients[0].message, "");
        assert_eq!(host.clients[0].status, client::Status::Ready);
        assert!(host.clients[0].busy_since.is_none());
    }

    #[test]
    fn a_failure_message_is_not_overwritten_or_cleared_by_progress() {
        let mut host = host_with_client();
        host.clients[0].status = client::Status::Failed;
        host.clients[0].message = "server crashed".to_owned();
        progress(
            &mut host,
            0,
            &json!({"token": "x", "value": {"kind": "begin", "title": "Indexing", "message": "1/2", "percentage": 50}}),
        );
        progress(&mut host, 0, &json!({"token": "x", "value": {"kind": "end"}}));
        assert_eq!(host.clients[0].status, client::Status::Failed);
        assert_eq!(host.clients[0].message, "server crashed");
    }

    #[test]
    fn an_indexing_status_shows_the_detail_and_the_seconds_elapsed() {
        let path = std::env::temp_dir().join(format!("silens-progress-{}.rs", std::process::id()));
        let root = crate::lsp::config::project_root(&path);
        let mut host = LspHost::default();
        host.config.enabled = true;
        let mut client = Client::spawn(&root, "rust", IDLE).expect("helper");
        client.status = client::Status::Indexing;
        client.message = "Indexing 5/21 (core)".to_owned();
        client.busy_since = Some(Instant::now() - Duration::from_secs(5));
        host.clients.push(client);
        let view = crate::lsp::status_view(&host, Some(&path)).expect("enabled host has a view");
        assert_eq!(view.label, format!("{IDLE} · Indexing 5/21 (core) · 5s"), "{}", view.label);
    }
}
