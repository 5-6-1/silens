//! Track workflow tokens reported by the server so the status names the latest phase.

use super::{LspHost, client};
use serde_json::Value;

pub(super) fn progress(host: &mut LspHost, index: usize, params: &Value) {
    let kind =
        params.get("value").and_then(|v| v.get("kind")).and_then(Value::as_str).unwrap_or("");
    let token = match params.get("token") {
        Some(Value::String(text)) => text.clone(),
        Some(other) => other.to_string(),
        None => String::new(),
    };
    let client = &mut host.clients[index];
    match kind {
        "begin" | "report" => {
            let previous =
                client.progress.iter().find(|(key, _, _)| key == &token).map(|(_, t, _)| t.clone());
            let title = params
                .get("value")
                .and_then(|v| v.get("title"))
                .and_then(Value::as_str)
                .map(str::to_owned)
                .or(previous);
            let pct = params.get("value").and_then(|v| v.get("percentage")).and_then(Value::as_u64);
            if let Some(title) = title {
                let text = match pct {
                    Some(p) => format!("{title} {p}%"),
                    None => title.clone(),
                };
                client.progress.retain(|(key, _, _)| key != &token);
                client.progress.push((token, title, text.clone()));
                client.message = text;
            }
            if client.status != client::Status::Failed {
                client.status = client::Status::Indexing;
            }
        }
        "end" => {
            client.progress.retain(|(key, _, _)| key != &token);
            if client.status != client::Status::Failed {
                client.status = if client.progress.is_empty() {
                    client::Status::Ready
                } else {
                    client::Status::Indexing
                };
            }
            client.message =
                client.progress.last().map(|(_, _, text)| text.clone()).unwrap_or_default();
        }
        _ => {}
    }
}
