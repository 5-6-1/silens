//! One language server process and the bookkeeping around it.

use super::config::split_command;
use super::progress::Progress;
use super::transport::{Event, Pending, Transport, notification, request};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    Starting,
    Indexing,
    Ready,
    Failed,
}

#[derive(Debug)]
pub(crate) struct Client {
    pub(crate) root: PathBuf,
    pub(crate) language: String,
    pub(crate) command: String,
    pub(crate) status: Status,
    pub(crate) message: String,
    pub(crate) transport: Transport,
    pub(crate) child: Child,
    pub(crate) next_id: i64,
    pub(crate) pending: HashMap<i64, Pending>,
    pub(crate) initialized: bool,
    pub(crate) docs: HashMap<PathBuf, DocumentSync>,
    pub(crate) log: Vec<String>,
    pub(crate) on_type_triggers: Vec<String>,
    pub(crate) inlay_hints: bool,
    pub(crate) resolve_inlay: bool,
    pub(crate) signature_help: bool,
    pub(crate) range_formatting: bool,
    pub(crate) completion: bool,
    pub(crate) resolve_completion: bool,
    pub(crate) completion_triggers: Vec<String>,
    pub(crate) semantic_tokens: bool,
    pub(crate) semantic_legend: Vec<String>,
    /// The server offers `textDocument/diagnostic`; semantic diagnostics must be pulled.
    pub(crate) pull_diagnostics: bool,
    /// Active `$/progress` tokens and their latest display text. Servers run several at once
    /// (scanning, indexing, fetching); one ending must not mark the whole server ready.
    pub(crate) progress: Vec<Progress>,
    /// When the server last went busy, so a long phase can show how long it has been running.
    pub(crate) busy_since: Option<Instant>,
}

#[derive(Debug)]
pub(crate) struct DocumentSync {
    pub(crate) version: i64,
    pub(crate) hash: u64,
    /// The exact text of `version`, used as the base for the next ranged change.
    pub(crate) sent_text: String,
    /// The current buffer has not been sent yet; diagnostics for an older text are ignored.
    pub(crate) clean: bool,
    pub(crate) last_change: Instant,
}

impl Client {
    pub(crate) fn spawn(root: &Path, language: &str, command: &str) -> Result<Self, String> {
        let (program, args) = split_command(command)?;
        let mut builder = Command::new(&program);
        builder
            .args(&args)
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            builder.creation_flags(0x0800_0000);
        }
        let mut child = builder.spawn().map_err(|error| concise_os_error(&error.to_string()))?;
        let stdin = child.stdin.take().ok_or("language server has no stdin")?;
        let stdout = child.stdout.take().ok_or("language server has no stdout")?;
        let stderr = child.stderr.take().ok_or("language server has no stderr")?;
        let transport = Transport::start(stdin, stdout, stderr);
        Ok(Self {
            root: root.to_path_buf(),
            language: language.to_owned(),
            command: command.to_owned(),
            status: Status::Starting,
            message: String::new(),
            transport,
            child,
            next_id: 1,
            pending: HashMap::new(),
            initialized: false,
            docs: HashMap::new(),
            log: Vec::new(),
            on_type_triggers: Vec::new(),
            inlay_hints: false,
            resolve_inlay: false,
            signature_help: false,
            range_formatting: false,
            completion: false,
            resolve_completion: false,
            completion_triggers: Vec::new(),
            semantic_tokens: false,
            semantic_legend: Vec::new(),
            pull_diagnostics: false,
            progress: Vec::new(),
            busy_since: None,
        })
    }

    pub(crate) fn notify(&self, method: &str, params: Value) {
        let _ = self.transport.tx.send(notification(method, params));
    }

    pub(crate) fn request(&mut self, method: &str, params: Value, path: &Path) -> i64 {
        let id = self.next_id;
        self.next_id += 1;
        self.pending.insert(
            id,
            Pending {
                method: method.to_owned(),
                path: path.to_path_buf(),
                sent: Instant::now(),
                versions: self
                    .docs
                    .iter()
                    .map(|(path, sync)| (super::config::friendly_canonical(path), sync.version))
                    .collect(),
                hash: self.docs.get(path).map(|sync| sync.hash),
                hover: None,
                format_range: None,
                pointer: false,
                owner: None,
            },
        );
        let _ = self.transport.tx.send(request(id, method, params));
        id
    }

    /// Sends a request whose reply belongs to one configuration instance's session.
    pub(crate) fn request_for(
        &mut self, method: &str, params: Value, path: &Path, owner: u64,
    ) -> i64 {
        let id = self.request(method, params, path);
        if let Some(pending) = self.pending.get_mut(&id) {
            pending.owner = Some(owner);
        }
        id
    }

    /// Adopt the capabilities the server actually advertised after `initialize`.
    pub(crate) fn configure(&mut self, capabilities: &Value) {
        let has = |key: &str| {
            capabilities.get(key).is_some_and(|v| !v.is_null() && v != &Value::Bool(false))
        };
        self.pull_diagnostics = has("diagnosticProvider");
        self.inlay_hints = has("inlayHintProvider");
        self.resolve_inlay = capabilities
            .get("inlayHintProvider")
            .and_then(|v| v.get("resolveProvider"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        self.signature_help = has("signatureHelpProvider");
        self.range_formatting = has("documentRangeFormattingProvider");
        let completion = capabilities.get("completionProvider");
        self.completion = has("completionProvider");
        self.resolve_completion = completion
            .and_then(|v| v.get("resolveProvider"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        self.completion_triggers.clear();
        if let Some(chars) = completion.and_then(|v| v.get("triggerCharacters")) {
            self.completion_triggers.extend(
                chars.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned),
            );
        }
        self.semantic_legend = if super::semantic::is_rust_analyzer(&self.language, &self.command) {
            super::semantic::legend(capabilities).unwrap_or_default()
        } else {
            Vec::new()
        };
        self.semantic_tokens = !self.semantic_legend.is_empty();
        self.on_type_triggers.clear();
        if let Some(on_type) = capabilities.get("documentOnTypeFormattingProvider") {
            if let Some(first) = on_type.get("firstTriggerCharacter").and_then(Value::as_str) {
                self.on_type_triggers.push(first.to_owned());
            }
            if let Some(more) = on_type.get("moreTriggerCharacter").and_then(Value::as_array) {
                self.on_type_triggers
                    .extend(more.iter().filter_map(Value::as_str).map(str::to_owned));
            }
        }
    }

    /// Drop in-flight inlay requests when the reader changes the feature's setting.
    pub(crate) fn forget_inlay_hints(&mut self) {
        super::transport::forget_pending(&mut self.pending, "textDocument/inlayHint");
    }

    /// The first message every server expects: capabilities we actually implement, plus the
    /// workspace folders and the progress token for `window/workDoneProgress`.
    pub(crate) fn initialize(&mut self) {
        let root_uri = uri(&self.root);
        let name = self
            .root
            .file_name()
            .map_or_else(|| "project".to_owned(), |n| n.to_string_lossy().into_owned());
        let mut params = json!({
            "processId": std::process::id(),
            "clientInfo": {"name": "silens", "version": env!("CARGO_PKG_VERSION")},
            "rootUri": root_uri,
            "rootPath": self.root.to_string_lossy(),
            "workspaceFolders": [{"uri": root_uri, "name": name}],
            "capabilities": {
                "workspace": {"workspaceFolders": true, "configuration": true, "workspaceEdit": {"documentChanges": true}, "executeCommand": {"dynamicRegistration": false}, "diagnostics": {"refreshSupport": true}},
                "textDocument": {
                    "synchronization": {"didSave": true, "dynamicRegistration": false},
                    "publishDiagnostics": {"versionSupport": true, "relatedInformation": true},
                    "diagnostic": {"dynamicRegistration": false, "relatedDocumentSupport": false},
                    "hover": {"contentFormat": ["markdown", "plaintext"]},
                    "definition": {"linkSupport": true},
                    "declaration": {"linkSupport": true},
                    "typeDefinition": {"linkSupport": true},
                    "implementation": {"linkSupport": true},
                    "references": {},
                    "documentFormatting": {"dynamicRegistration": false},
                    "documentRangeFormatting": {"dynamicRegistration": false},
                    "documentOnTypeFormatting": {"dynamicRegistration": false},
                    "signatureHelp": {"signatureInformation": {"documentationFormat": ["markdown", "plaintext"], "parameterInformation": {"labelOffsetSupport": true}, "activeParameterSupport": true}},
                    "rename": {"prepareSupport": false},
                    "completion": {"completionItem": {"snippetSupport": true, "documentationFormat": ["markdown", "plaintext"], "resolveSupport": {"properties": ["documentation", "detail", "additionalTextEdits", "command"]}, "insertReplaceSupport": false}, "contextSupport": true},
                    "inlayHint": {"resolveSupport": {"properties": ["tooltip", "textEdits", "label.tooltip", "label.location", "label.command"]}},
                    "codeAction": {"codeActionLiteralSupport": {"codeActionKind": {"valueSet": ["quickfix", "refactor", "source"]}}, "resolveSupport": {"properties": ["edit"]}}
                },
                "window": {"workDoneProgress": true}
            }
        });
        if super::semantic::is_rust_analyzer(&self.language, &self.command) {
            params["capabilities"]["textDocument"]["semanticTokens"] = json!({
                "requests": {"full": true, "range": false},
                "tokenTypes": super::semantic::TOKEN_TYPES,
                "tokenModifiers": super::semantic::TOKEN_MODIFIERS,
                "formats": ["relative"]
            });
        }
        let root = self.root.clone();
        self.request("initialize", params, &root);
    }

    pub(crate) fn shutdown(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            self.request("shutdown", Value::Null, Path::new(""));
            self.notify("exit", Value::Null);
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.pending.clear();
        if self.child.try_wait().ok().flatten().is_none() {
            // Servers spawn helpers such as rust-analyzer's proc-macro server. Killing only the
            // direct child would leave those helpers behind, so ask the OS for the whole tree.
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                let _ = Command::new("taskkill")
                    .args(["/PID", &self.child.id().to_string(), "/T", "/F"])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .creation_flags(0x0800_0000)
                    .status();
            }
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// File URI with percent-encoded Windows drive and spaces.
pub(crate) fn uri(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let mut out = String::from("file:///");
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' | b':' => {
                out.push(byte as char);
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

pub(crate) fn path_from_uri(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file:///")?;
    let mut bytes = Vec::new();
    let mut chars = rest.bytes();
    while let Some(byte) = chars.next() {
        if byte == b'%' {
            let hi = chars.next()?;
            let lo = chars.next()?;
            let hex = [hi, lo];
            let text = std::str::from_utf8(&hex).ok()?;
            bytes.push(u8::from_str_radix(text, 16).ok()?);
        } else {
            bytes.push(byte);
        }
    }
    Some(PathBuf::from(String::from_utf8_lossy(&bytes).replace('/', "\\")))
}

pub(crate) const SLOW_REQUEST: Duration = Duration::from_secs(20);

/// The operating system's sentence is useful in the panel; Rust's numeric suffix is not.
fn concise_os_error(text: &str) -> String {
    text.rfind(" (os error ").map_or(text, |at| &text[..at]).trim().to_owned()
}

#[allow(dead_code)]
pub(crate) fn is_exited(client: &mut Client) -> bool {
    matches!(client.child.try_wait(), Ok(Some(_)))
}

#[allow(dead_code)]
pub(crate) fn event_closed(events: &[Event]) -> bool {
    events.iter().any(|event| matches!(event, Event::Closed(_)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uris_round_trip_spaces_and_unicode() {
        let path = Path::new(r"C:\Users\张三\my project\a.rs");
        assert_eq!(path_from_uri(&uri(path)).as_deref(), Some(path));
        assert!(uri(path).starts_with("file:///C:/Users/"));
    }

    #[test]
    fn a_start_failure_keeps_the_system_sentence_without_the_raw_error_code() {
        assert_eq!(concise_os_error("cannot find the file (os error 2)"), "cannot find the file");
        assert_eq!(concise_os_error("permission denied"), "permission denied");
    }
}
