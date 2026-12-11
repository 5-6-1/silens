//! A Model Context Protocol adapter over the control channel.
//!
//! MCP is JSON-RPC 2.0 between a host (an editor, an agent) and a server that offers tools and
//! resources. `just-open --mcp` is that server, speaking newline-delimited JSON on stdin/stdout, and
//! it deliberately contains no behaviour of its own: every call is formatted into one control line
//! and sent through [`crate::control::send`], which is the same path `--cmd` uses. One
//! implementation, two encodings — the alternative is a second API that drifts from the first, and
//! this project has already been bitten by exactly that.
//!
//! Notifications are polled from the adapter (the window has no push), diffed, and written as
//! `notifications/resources/updated` with a `reason` of `active_changed` or `dirty_changed`.

use std::io::{BufRead, Write};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

use crate::mcp_json::{active_tab, matches_of, tabs_of};
use crate::mcp_subscribe::{Subscriptions, uri_of};
use crate::mcp_tools::{OPTIONAL, TOOLS};

/// What this server speaks when a host asks for nothing in particular, and the versions it can
/// speak back: nothing below has changed shape between them, so a host that names one of these
/// gets its own version rather than a negotiation failure.
const PROTOCOL: &str = "2024-11-05";
const KNOWN: &[&str] = &["2024-11-05", "2025-03-26", "2025-06-18"];
const SERVER: &str = "just-open";

/// Serve MCP on stdio for one host.
pub(crate) fn serve() {
    let output = Arc::new(Mutex::new(std::io::stdout()));
    let subscribed = Subscriptions::new();
    let watcher = Arc::clone(&output);
    let watched = subscribed.clone();
    std::thread::spawn(move || watch(&watcher, &watched));
    run(std::io::stdin().lock(), output, subscribed);
}

/// A JSON-RPC error reply.
fn error(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// A JSON-RPC result reply.
fn result(id: &Value, value: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": value})
}

/// Run the adapter: one JSON object per line in, one per line out.
pub(crate) fn run<R: BufRead, W: Write + Send + 'static>(
    input: R, output: Arc<Mutex<W>>, subscribed: Subscriptions,
) {
    let mut initialized = false;
    for line in input.lines() {
        let Ok(line) = line else {
            break;
        };
        if line.trim().is_empty() {
            continue;
        }
        let Ok(request) = serde_json::from_str::<Value>(&line) else {
            let reply = error(&Value::Null, -32700, "parse failed: not valid JSON");
            write_reply(&output, &reply);
            continue;
        };
        let method = request.get("method").and_then(Value::as_str).unwrap_or_default();
        let id = request.get("id").cloned().unwrap_or(Value::Null);
        // A notification has no id and expects no reply.
        let is_notification = request.get("id").is_none();
        if method == "initialize" {
            initialized = true;
        } else if !initialized && !is_notification {
            let reply = error(&id, -32002, "initialize has not been called");
            write_reply(&output, &reply);
            continue;
        }
        let reply = dispatch(method, &request, &id, &subscribed);
        if let Some(reply) = reply.filter(|_| !is_notification) {
            write_reply(&output, &reply);
        }
    }
}

fn write_reply<W: Write>(output: &Arc<Mutex<W>>, reply: &Value) {
    if let Ok(mut out) = output.lock() {
        let _ = writeln!(out, "{reply}");
        let _ = out.flush();
    }
}

/// Answer one request.
fn dispatch(
    method: &str, request: &Value, id: &Value, subscribed: &Subscriptions,
) -> Option<Value> {
    match method {
        "initialize" => Some(result(
            id,
            json!({
                "protocolVersion": spoken(request),
                "capabilities": {"tools": {}, "resources": {"subscribe": true}},
                "serverInfo": {"name": SERVER, "version": env!("CARGO_PKG_VERSION")},
            }),
        )),
        "notifications/initialized" => None,
        "tools/list" => Some(result(id, json!({"tools": tool_specs()}))),
        "tools/call" => Some(tool_call(request, id)),
        "resources/list" => Some(result(id, resources())),
        "resources/read" => Some(resource_read(request, id)),
        "resources/subscribe" => Some(remember(request, id, subscribed, true)),
        "resources/unsubscribe" => Some(remember(request, id, subscribed, false)),
        "ping" => Some(result(id, json!({}))),
        other => Some(error(id, -32601, &format!("unsupported method: {other}"))),
    }
}

/// Add or remove one resource URI from the subscribed set. A host that never subscribes never
/// receives a notification, which is what the protocol asks for and what a busy window needs.
fn remember(request: &Value, id: &Value, subscribed: &Subscriptions, add: bool) -> Value {
    let Some(uri) = request
        .get("params")
        .and_then(|params| params.get("uri"))
        .and_then(Value::as_str)
        .map(str::to_owned)
    else {
        return error(id, -32602, "uri is missing");
    };
    match if add { subscribed.add(&uri) } else { subscribed.remove(&uri) } {
        Ok(()) => result(id, json!({})),
        Err(message) => error(id, -32602, &message),
    }
}

/// The resources this server offers. The tab list and the active tab are JSON because a host
/// wants fields, not a table it has to split; the text of the file is plain because that is what
/// it is.
fn resources() -> Value {
    json!({"resources": [
        {"uri": "justopen://tabs", "name": "tabs", "mimeType": "application/json"},
        {"uri": "justopen://active", "name": "active tab", "mimeType": "application/json"},
        {"uri": "justopen://text", "name": "text of the active tab", "mimeType": "text/plain"},
        {"uri": "justopen://matches", "name": "results of the last search", "mimeType": "application/json"},
    ]})
}

/// The version to answer `initialize` with: the host's own when we know it, ours otherwise.
fn spoken(request: &Value) -> &'static str {
    let asked = request
        .get("params")
        .and_then(|params| params.get("protocolVersion"))
        .and_then(Value::as_str);
    asked
        .and_then(|version| KNOWN.iter().find(|known| **known == version).copied())
        .unwrap_or(PROTOCOL)
}

/// The `tools/list` payload.
fn tool_specs() -> Vec<Value> {
    TOOLS
        .iter()
        .map(|tool| {
            let mut properties = serde_json::Map::new();
            let mut required = Vec::new();
            for (name, kind) in tool.args {
                properties.insert(
                    (*name).to_owned(),
                    json!({"type": kind, "description": name.to_string()}),
                );
                // An optional argument is described but not demanded: a host that validates
                // against this schema must not refuse `read 10`, which the command line reads
                // as "from line ten on".
                if !OPTIONAL.contains(name) {
                    required.push(Value::String((*name).to_owned()));
                }
            }
            json!({
                "name": tool.name,
                "description": tool.description,
                "inputSchema": {
                    "type": "object",
                    "properties": properties,
                    "required": required,
                },
            })
        })
        .collect()
}

/// `tools/call`: format the arguments into one control line and send it.
fn tool_call(request: &Value, id: &Value) -> Value {
    let params = request.get("params").cloned().unwrap_or(Value::Null);
    let name = params.get("name").and_then(Value::as_str).unwrap_or_default();
    let Some(tool) = TOOLS.iter().find(|tool| tool.name == name) else {
        return error(id, -32602, &format!("no such tool: {name}"));
    };
    let arguments = params.get("arguments").cloned().unwrap_or(json!({}));
    let mut values = Vec::new();
    for (argument, kind) in tool.args {
        let Some(value) = arguments.get(*argument) else {
            if OPTIONAL.contains(argument) {
                values.push(String::new());
                continue;
            }
            return error(id, -32602, &format!("missing argument {argument}"));
        };
        let text = if *kind == "string" {
            match value.as_str() {
                Some(text) => text.to_owned(),
                None => return error(id, -32602, &format!("{argument} must be a string")),
            }
        } else {
            match value.as_i64() {
                Some(number) => number.to_string(),
                None => return error(id, -32602, &format!("{argument} must be an integer")),
            }
        };
        values.push(text);
    }
    let line = (tool.line)(&values);
    match crate::control::send(&line) {
        Ok(answer) => result(
            id,
            json!({
                "content": [{"type": "text", "text": answer.clone()}],
                // The channel marks a refusal with `error: ` on its first line, and that is the
                // only thing a host may treat as a failed call.
                "isError": refused(&answer),
            }),
        ),
        Err(message) => {
            result(id, json!({"content": [{"type": "text", "text": message}], "isError": true}))
        }
    }
}

/// `resources/read`: a resource is a control answer with a stable name.
fn resource_read(request: &Value, id: &Value) -> Value {
    let uri = request
        .get("params")
        .and_then(|params| params.get("uri"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    let (line, kind) = match uri {
        "justopen://tabs" => ("tabs", Kind::Tabs),
        "justopen://active" => ("tabs", Kind::Active),
        "justopen://text" => ("read 1", Kind::Text),
        "justopen://matches" => ("matches", Kind::Matches),
        other => return error(id, -32602, &format!("no such resource: {other}")),
    };
    let answer = match crate::control::send(line) {
        Ok(answer) => answer,
        Err(message) => return error(id, -32000, &message),
    };
    let (mime, text) = match kind {
        Kind::Tabs => ("application/json", tabs_of(&answer).to_string()),
        Kind::Active => ("application/json", active_tab(&answer).to_string()),
        Kind::Text => ("text/plain", answer),
        Kind::Matches => {
            if refused(&answer) {
                return error(id, -32000, answer.trim_end_matches('\n'));
            }
            ("application/json", matches_of(&answer).to_string())
        }
    };
    result(id, json!({"contents": [{"uri": uri, "mimeType": mime, "text": text}]}))
}

/// What a resource holds.
enum Kind {
    Tabs,
    Active,
    Text,
    Matches,
}

/// Whether a control answer reports a refusal. The prefix is the protocol between the window and
/// every caller (`Reply::to_line` writes it), so it is the only thing a host may read as failure.
fn refused(answer: &str) -> bool {
    answer.starts_with("error:")
}

/// What a host is told about state changes, as MCP resource-updated notifications.
pub(crate) fn notification(reason: &str) -> Value {
    let uri = uri_of(reason);
    json!({
        "jsonrpc": "2.0",
        "method": "notifications/resources/updated",
        "params": {"uri": uri, "reason": reason},
    })
}

/// What changed between two `tabs` polls, if anything.
///
/// The first poll is the baseline: a host is not told about state it just asked for. The line
/// that moves is the active tab; any other difference is the dirty set.
fn transition(previous: &Option<(String, String)>, tabs: &str) -> Option<&'static str> {
    // Identity, not the whole line: the dirty flag lives on the active tab's line too, so
    // comparing lines would report every edit as a tab switch.
    fn active(text: &str) -> String {
        text.lines()
            .find(|line| line.starts_with('*'))
            .map(|line| {
                let index = line.split('\t').next().unwrap_or_default().trim_start_matches('*');
                let path = line.rsplit('\t').next().unwrap_or_default();
                format!("{index}|{path}")
            })
            .unwrap_or_default()
    }
    let previous = previous.as_ref()?;
    if active(&previous.1) != active(tabs) {
        return Some("active_changed");
    }
    (previous.1 != tabs).then_some("dirty_changed")
}

/// Poll the window and emit a notification whenever the active tab or the dirty set changed.
///
/// The window has no way to push, so the adapter polls — at one call a second that is invisible
/// next to what a host does, and it keeps the app free of MCP-specific plumbing.
pub(crate) fn watch<W: Write>(output: &Arc<Mutex<W>>, subscribed: &Subscriptions) {
    let mut last: Option<(String, String)> = None;
    loop {
        std::thread::sleep(std::time::Duration::from_millis(1000));
        let Ok(tabs) = crate::control::send("tabs") else {
            continue;
        };
        if let Some(reason) = transition(&last, &tabs)
            && subscribed.told(reason).is_some()
        {
            write_reply(output, &notification(reason));
        }
        last = Some((tabs.lines().next().unwrap_or_default().to_owned(), tabs.clone()));
    }
}

#[cfg(test)]
#[path = "mcp_tests.rs"]
mod mcp_tests;
