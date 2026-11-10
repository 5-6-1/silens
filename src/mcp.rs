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

use crate::mcp_tools::TOOLS;

/// What this server speaks. A client that only knows a later version can still call us: the tools
/// and resources below have not changed shape.
const PROTOCOL: &str = "2024-11-05";
const SERVER: &str = "just-open";

/// Serve MCP on stdio for one host.
pub(crate) fn serve() {
    let output = Arc::new(Mutex::new(std::io::stdout()));
    let watcher = Arc::clone(&output);
    std::thread::spawn(move || watch(&watcher));
    run(std::io::stdin().lock(), output);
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
pub(crate) fn run<R: BufRead, W: Write + Send + 'static>(input: R, output: Arc<Mutex<W>>) {
    let mut initialized = false;
    for line in input.lines() {
        let Ok(line) = line else {
            break;
        };
        if line.trim().is_empty() {
            continue;
        }
        let Ok(request) = serde_json::from_str::<Value>(&line) else {
            let reply = error(&Value::Null, -32700, "解析失败：不是合法的 JSON");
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
            let reply = error(&id, -32002, "还没有 initialize");
            write_reply(&output, &reply);
            continue;
        }
        let reply = dispatch(method, &request, &id);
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
fn dispatch(method: &str, request: &Value, id: &Value) -> Option<Value> {
    match method {
        "initialize" => Some(result(
            id,
            json!({
                "protocolVersion": PROTOCOL,
                "capabilities": {"tools": {}, "resources": {}},
                "serverInfo": {"name": SERVER, "version": env!("CARGO_PKG_VERSION")},
            }),
        )),
        "notifications/initialized" => None,
        "tools/list" => Some(result(id, json!({"tools": tool_specs()}))),
        "tools/call" => Some(tool_call(request, id)),
        "resources/list" => Some(result(
            id,
            json!({"resources": [
                {"uri": "justopen://tabs", "name": "标签", "mimeType": "text/plain"},
                {"uri": "justopen://active", "name": "当前标签", "mimeType": "text/plain"},
            ]}),
        )),
        "resources/read" => Some(resource_read(request, id)),
        "ping" => Some(result(id, json!({}))),
        other => Some(error(id, -32601, &format!("不支持的方法：{other}"))),
    }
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
                required.push(Value::String((*name).to_owned()));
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
        return error(id, -32602, &format!("没有这个工具：{name}"));
    };
    let arguments = params.get("arguments").cloned().unwrap_or(json!({}));
    let mut values = Vec::new();
    for (argument, kind) in tool.args {
        let value = arguments.get(*argument);
        let Some(value) = value else {
            return error(id, -32602, &format!("缺少参数 {argument}"));
        };
        let text = if *kind == "string" {
            match value.as_str() {
                Some(text) => text.to_owned(),
                None => return error(id, -32602, &format!("{argument} 应该是字符串")),
            }
        } else {
            match value.as_i64() {
                Some(number) => number.to_string(),
                None => return error(id, -32602, &format!("{argument} 应该是整数")),
            }
        };
        values.push(text);
    }
    let line = (tool.line)(&values);
    match crate::control::send(&line) {
        Ok(answer) => result(
            id,
            json!({
                "content": [{"type": "text", "text": answer}],
                "isError": answer.starts_with("error"),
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
    let line = match uri {
        "justopen://tabs" => "tabs",
        "justopen://active" => "status",
        other => return error(id, -32602, &format!("没有这个资源：{other}")),
    };
    match crate::control::send(line) {
        Ok(answer) => result(
            id,
            json!({"contents": [{"uri": uri, "mimeType": "text/plain", "text": answer}]}),
        ),
        Err(message) => error(id, -32000, &message),
    }
}

/// What a host is told about state changes, as MCP resource-updated notifications.
pub(crate) fn notification(reason: &str) -> Value {
    let uri = if reason == "active_changed" { "justopen://active" } else { "justopen://tabs" };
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
pub(crate) fn watch<W: Write>(output: &Arc<Mutex<W>>) {
    let mut last: Option<(String, String)> = None;
    loop {
        std::thread::sleep(std::time::Duration::from_millis(1000));
        let Ok(tabs) = crate::control::send("tabs") else {
            continue;
        };
        if let Some(reason) = transition(&last, &tabs) {
            write_reply(output, &notification(reason));
        }
        last = Some((tabs.lines().next().unwrap_or_default().to_owned(), tabs.clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_becomes_a_command_the_window_understands() {
        // The table and `Command::parse` must agree, or a tool call reaches the window as garbage.
        for tool in TOOLS {
            // Plausible values: an integer argument must look like one, or the parse check
            // would fail for the test's reasons rather than the table's.
            let args: Vec<String> = tool
                .args
                .iter()
                .map(|(_, kind)| if *kind == "integer" { "7".to_owned() } else { "x".to_owned() })
                .collect();
            let line = (tool.line)(&args);
            assert!(
                !matches!(
                    crate::control::Command::parse(&line),
                    crate::control::Command::Unknown(_)
                ),
                "{} produced {line:?}, which the window does not understand",
                tool.name
            );
        }
    }

    #[test]
    fn tools_list_covers_every_command_the_channel_has() {
        let names: Vec<&str> = TOOLS.iter().map(|tool| tool.name).collect();
        for wanted in [
            "status", "tabs", "open", "goto", "find", "outline", "select", "insert", "replace",
            "config", "syntax", "save", "close",
        ] {
            assert!(names.contains(&wanted), "{wanted} has no tool: {names:?}");
        }
    }

    #[test]
    fn an_unknown_method_is_a_jsonrpc_error_not_a_silent_drop() {
        let reply = dispatch("nonsense", &json!({}), &json!(7)).expect("a reply");
        assert_eq!(reply["error"]["code"], -32601);
        assert_eq!(reply["id"], 7);
    }

    #[test]
    fn an_unknown_tool_names_itself_in_the_error() {
        let reply = tool_call(&json!({"params": {"name": "explode"}}), &json!(1));
        assert_eq!(reply["error"]["code"], -32602);
        assert!(reply["error"]["message"].as_str().unwrap().contains("explode"));
    }

    #[test]
    fn a_missing_argument_is_reported_rather_than_sent_as_empty() {
        let reply = tool_call(&json!({"params": {"name": "goto", "arguments": {}}}), &json!(2));
        assert_eq!(reply["error"]["code"], -32602);
    }

    #[test]
    fn the_first_poll_is_silent_and_later_changes_are_named() {
        let one = "*0\tclean\t默认\ta.txt";
        let first = Some((one.to_owned(), one.to_owned()));
        assert_eq!(transition(&None, one), None, "no baseline yet");
        assert_eq!(transition(&first, one), None);
        assert_eq!(
            transition(&first, "*0\tdirty\t默认\ta.txt"),
            Some("dirty_changed"),
            "same active tab, the dirty flag moved"
        );
        assert_eq!(
            transition(&first, "*1\tclean\t默认\tb.txt\n0\tclean\t默认\ta.txt"),
            Some("active_changed")
        );
    }
    #[test]
    fn initialize_answers_with_the_protocol_and_capabilities() {
        let reply = dispatch("initialize", &json!({}), &json!(0)).expect("a reply");
        assert_eq!(reply["result"]["protocolVersion"], PROTOCOL);
        assert!(reply["result"]["capabilities"]["tools"].is_object());
    }
}
