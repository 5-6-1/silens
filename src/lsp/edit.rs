//! Turning protocol locations and `TextEdit`s into silens document operations.

use super::client::path_from_uri;
use super::documents::offset_at;
use crate::App;
use serde_json::Value;
use std::path::{Path, PathBuf};

pub(crate) use super::workspace_edit::apply_workspace_edit_with_clients;

/// Parameters for `textDocument/signatureHelp`.
///
/// `SignatureHelpContext.isRetrigger` is required by the protocol even when the request is
/// started by hand, and strict servers reject the whole request when it is missing.
pub(crate) fn signature_params(
    uri: &str, line: usize, character: usize, trigger: Option<char>, is_retrigger: bool,
) -> Value {
    let mut context = serde_json::json!({
        "triggerKind": if trigger.is_some() { 2 } else { 1 },
        "isRetrigger": is_retrigger,
    });
    if let Some(ch) = trigger {
        context["triggerCharacter"] = Value::String(ch.to_string());
    }
    serde_json::json!({
        "textDocument": {"uri": uri},
        "position": {"line": line, "character": character},
        "context": context,
    })
}

/// A single-document request context: active editable file and its running server.
pub(crate) struct Ctx {
    pub(crate) path: PathBuf,
    pub(crate) text: String,
    pub(crate) caret: usize,
    pub(crate) selection: Option<(usize, usize)>,
    pub(crate) client: usize,
    pub(crate) line: usize,
    pub(crate) character: usize,
}

pub(crate) fn context(app: &App) -> Option<Ctx> {
    context_with(app, &app.lsp.clients)
}

/// The same context while `tick` holds the language host outside `app`.
pub(crate) fn context_with(app: &App, clients: &[super::client::Client]) -> Option<Ctx> {
    if !matches!(app.mode, crate::Mode::Edit) || !app.editable() {
        return None;
    }
    let index = app.active;
    let path = app.file_path_of(index)?;
    let doc = app.state.get(index)?.edit.editor.as_ref()?;
    let root = super::config::project_root(&path);
    let language = super::config::language_of(&path)?;
    let client =
        clients.iter().position(|c| c.root == root && c.language == language && c.initialized)?;
    let text = doc.text().into_owned();
    let caret = doc.caret();
    let selection = doc.selection().filter(|(from, to)| from != to);
    let (line, character) = super::documents::position_of(&text, caret);
    Some(Ctx { path, text, caret, selection, client, line, character })
}

pub(crate) fn request_at(
    app: &mut App, method: &str, extra: serde_json::Map<String, Value>,
) -> Option<i64> {
    let ctx = context(app)?;
    if method != "textDocument/completion" {
        app.lsp.completion_request = None;
    }
    let mut params = serde_json::Map::new();
    params.insert(
        "textDocument".to_owned(),
        serde_json::json!({"uri": super::client::uri(&ctx.path)}),
    );
    let position = serde_json::json!({"line": ctx.line, "character": ctx.character});
    match method {
        "textDocument/hover" => {
            params.insert("position".to_owned(), position);
            params.extend(extra);
            let client = &mut app.lsp.clients[ctx.client];
            let id = client.request(method, Value::Object(params), &ctx.path);
            if let Some(pending) = client.pending.get_mut(&id) {
                pending.hover = Some(super::transport::HoverOrigin::Caret);
            }
            // A manual card belongs to the caret, not to the pointer that may have opened the
            // previous one.
            app.lsp.forget_pointer_hover();
            if matches!(app.lsp.popup.as_ref(), Some(popup) if matches!(popup.kind, super::PopupKind::Hover))
            {
                app.lsp.popup = None;
            }
            return Some(id);
        }
        "textDocument/completion" => {
            params.insert("position".to_owned(), position);
            params.insert("context".to_owned(), serde_json::json!({"triggerKind": 1}));
        }
        "textDocument/references" => {
            params.insert("position".to_owned(), position);
            params.insert("context".to_owned(), serde_json::json!({"includeDeclaration": true}));
        }
        "textDocument/formatting" => {
            let settings = &app.settings;
            params.insert(
                "options".to_owned(),
                serde_json::json!({
                    "tabSize": usize::from(settings.tab_width),
                    "insertSpaces": !settings.indent_tabs
                }),
            );
        }
        "textDocument/rangeFormatting" => {
            let settings = &app.settings;
            params.insert(
                "options".to_owned(),
                serde_json::json!({
                    "tabSize": usize::from(settings.tab_width),
                    "insertSpaces": !settings.indent_tabs
                }),
            );
            let (from, to) = ctx.selection.unwrap_or((ctx.caret, ctx.caret));
            let (from_line, from_character) = super::documents::position_of(&ctx.text, from);
            let (to_line, to_character) = super::documents::position_of(&ctx.text, to);
            let client = &mut app.lsp.clients[ctx.client];
            if !client.range_formatting {
                let id =
                    client.request("textDocument/formatting", Value::Object(params), &ctx.path);
                if let Some(pending) = client.pending.get_mut(&id) {
                    pending.format_range = Some((from, to));
                }
                return Some(id);
            }
            params.insert(
                "range".to_owned(),
                serde_json::json!({
                    "start": {"line": from_line, "character": from_character},
                    "end": {"line": to_line, "character": to_character}
                }),
            );
        }
        "textDocument/codeAction" => {
            // Code actions are asked for a range, not a bare position.
            let (from, to) = ctx.selection.unwrap_or((ctx.caret, ctx.caret));
            let (from_line, from_character) = super::documents::position_of(&ctx.text, from);
            let (to_line, to_character) = super::documents::position_of(&ctx.text, to);
            params.insert(
                "range".to_owned(),
                serde_json::json!({
                    "start": {"line": from_line, "character": from_character},
                    "end": {"line": to_line, "character": to_character}
                }),
            );
        }
        "textDocument/signatureHelp" => {
            let request = signature_params(
                &super::client::uri(&ctx.path),
                ctx.line,
                ctx.character,
                None,
                app.lsp.signature.is_some(),
            );
            let client = &mut app.lsp.clients[ctx.client];
            return Some(client.request(method, request, &ctx.path));
        }
        _ => {
            params.insert("position".to_owned(), position);
        }
    }
    params.extend(extra);
    let client = &mut app.lsp.clients[ctx.client];
    let id = client.request(method, Value::Object(params), &ctx.path);
    if method == "textDocument/completion" {
        let hash = super::query::hash_text(&ctx.text);
        super::completion::remember(
            &mut app.lsp,
            ctx.client,
            id,
            &ctx.path,
            ctx.caret,
            hash,
            false,
        );
    }
    Some(id)
}

fn same_path(left: &Path, right: &Path) -> bool {
    if cfg!(windows) {
        left.to_string_lossy().eq_ignore_ascii_case(&right.to_string_lossy())
    } else {
        left == right
    }
}

fn tab_for_path(app: &App, path: &Path) -> Option<usize> {
    (0..app.tabs.len())
        .find(|&index| app.file_path_of(index).is_some_and(|open| same_path(&open, path)))
}

/// Jump to a byte offset in a known file. The tab is opened if it is a project file on disk.
pub(crate) fn jump(app: &mut App, path: &Path, byte: usize) -> bool {
    let index = match tab_for_path(app, path) {
        Some(index) => index,
        None => {
            app.open(path.to_path_buf());
            let Some(index) = tab_for_path(app, path) else { return false };
            index
        }
    };
    app.focus_tab(index);
    app.mode = crate::Mode::Edit;
    // A freshly opened tab builds its editor on the first frame that draws it. Seed the buffer
    // here so the destination can receive its caret before that frame, not at byte zero.
    if app.state.get(index).is_some_and(|state| state.edit.editor.is_none()) {
        app.ensure_buffer();
    }
    let Some(state) = app.state.get_mut(index) else { return false };
    let Some(doc) = state.edit.editor.as_mut() else { return false };
    let at = byte.min(doc.len());
    doc.move_caret(at, false);
    state.view.keep_caret = None;
    state.view.reveal = Some(at);
    state.view.edit_pending = true;
    true
}

pub(crate) fn apply_locations(
    app: &mut App, _path: &Path, loc: &Value,
) -> Option<(PathBuf, usize, usize)> {
    let start = loc.get("range")?.get("start")?;
    let target_uri = loc.get("uri").and_then(Value::as_str)?;
    let target = path_from_uri(target_uri)?;
    let line = start.get("line")?.as_u64()? as usize;
    let character = start.get("character")?.as_u64()? as usize;
    let end_character = loc
        .get("range")
        .and_then(|r| r.get("end"))
        .and_then(|e| e.get("character"))
        .and_then(Value::as_u64)
        .unwrap_or(character as u64) as usize;
    // Prefer whichever editor already holds this file: it may have unsaved text, and its path
    // spelling may differ from the URI only by case on Windows.
    let text = tab_for_path(app, &target)
        .and_then(|index| app.state.get(index)?.edit.editor.as_ref())
        .map(|doc| doc.text().into_owned())
        .or_else(|| std::fs::read_to_string(&target).ok())?;
    let byte = offset_at(&text, line, character);
    Some((target, byte, offset_at(&text, line, end_character)))
}

/// Convert LSP UTF-16 edits to byte ranges against `text`.
pub(super) fn byte_edits(
    text: &str, edits: &[Value],
) -> Result<Vec<(usize, usize, String)>, String> {
    let mut out = Vec::new();
    for edit in edits {
        let range = edit.get("range").ok_or("edit without range")?;
        let start = range.get("start").ok_or("range without start")?;
        let end = range.get("end").ok_or("range without end")?;
        let line = |v: &Value| v.get("line").and_then(Value::as_u64).map(|n| n as usize);
        let char_col = |v: &Value| v.get("character").and_then(Value::as_u64).map(|n| n as usize);
        let (sl, sc) = (line(start).ok_or("bad start")?, char_col(start).ok_or("bad start")?);
        let (el, ec) = (line(end).ok_or("bad end")?, char_col(end).ok_or("bad end")?);
        let new_text = edit.get("newText").and_then(Value::as_str).ok_or("edit without newText")?;
        out.push((offset_at(text, sl, sc), offset_at(text, el, ec), new_text.to_owned()));
    }
    Ok(out)
}

pub(crate) fn apply_to_tab(app: &mut App, index: usize, edits: &[Value]) -> Result<bool, String> {
    let text = app
        .state
        .get(index)
        .and_then(|s| s.edit.editor.as_ref())
        .map(|d| d.text().into_owned())
        .ok_or("this tab has no editable text")?;
    let bytes = byte_edits(&text, edits)?;
    let doc =
        app.state.get_mut(index).and_then(|s| s.edit.editor.as_mut()).ok_or("tab vanished")?;
    let changed = doc.apply_lsp_edits(&bytes);
    if changed {
        app.note_edit_changed(index);
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_edits_translate_utf16_columns_on_crlf_and_cjk() {
        let text = "a😀b\r\n中文";
        let edits = vec![
            serde_json::json!({
                "range": {"start": {"line": 0, "character": 1}, "end": {"line": 0, "character": 3}},
                "newText": "X"
            }),
            serde_json::json!({
                "range": {"start": {"line": 1, "character": 1}, "end": {"line": 1, "character": 2}},
                "newText": "Y"
            }),
        ];
        let converted = byte_edits(text, &edits).expect("valid edits");
        assert_eq!(converted, vec![(1, 5, "X".to_owned()), (11, 14, "Y".to_owned())]);
        let mut result = text.to_owned();
        for (from, to, insert) in converted.into_iter().rev() {
            result.replace_range(from..to, &insert);
        }
        assert_eq!(result, "aXb\r\n中Y");
    }

    #[test]
    fn byte_edits_reject_a_missing_range() {
        let error = byte_edits("abc", &[serde_json::json!({"newText": "x"})]).unwrap_err();
        assert!(error.contains("range"));
    }

    #[test]
    fn manual_signature_requests_always_carry_whether_they_retrigger() {
        let uri = "file:///C:/project/src/main.rs";
        let first = signature_params(uri, 7, 13, None, false);
        assert_eq!(first["context"], serde_json::json!({"triggerKind": 1, "isRetrigger": false}));
        let again = signature_params(uri, 7, 13, None, true);
        assert_eq!(again["context"], serde_json::json!({"triggerKind": 1, "isRetrigger": true}));
    }

    #[test]
    fn typed_signature_requests_name_their_trigger_and_retrigger_state() {
        let uri = "file:///C:/project/src/main.rs";
        let open = signature_params(uri, 7, 13, Some('('), false);
        assert_eq!(open["position"], serde_json::json!({"line": 7, "character": 13}));
        assert_eq!(
            open["context"],
            serde_json::json!({"triggerKind": 2, "triggerCharacter": "(", "isRetrigger": false})
        );
        let comma = signature_params(uri, 7, 18, Some(','), true);
        assert_eq!(
            comma["context"],
            serde_json::json!({"triggerKind": 2, "triggerCharacter": ",", "isRetrigger": true})
        );
    }
}

#[cfg(test)]
#[path = "edit_jump_tests.rs"]
mod jump_tests;
