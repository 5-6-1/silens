//! Request parameters for signature help.

use serde_json::Value;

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
