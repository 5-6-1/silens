//! Signature help model, including the label slices that identify each active parameter.

use super::features::markup;
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SignatureParameter {
    pub(crate) label: String,
    pub(crate) documentation: String,
    /// UTF-8 byte range inside the owning signature label.
    pub(crate) range: Option<std::ops::Range<usize>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SignatureInfo {
    pub(crate) label: String,
    pub(crate) documentation: String,
    pub(crate) parameters: Vec<SignatureParameter>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SignatureHelp {
    pub(crate) signatures: Vec<SignatureInfo>,
    pub(crate) active_signature: usize,
    pub(crate) active_parameter: usize,
}

pub(crate) fn signature_help(result: &Value) -> Option<SignatureHelp> {
    let signatures: Vec<SignatureInfo> = result
        .get("signatures")?
        .as_array()?
        .iter()
        .filter_map(|item| {
            let label = item.get("label")?.as_str()?.to_owned();
            let parameters = item
                .get("parameters")
                .and_then(Value::as_array)
                .and_then(|list| parameters(&label, list))
                .unwrap_or_default();
            Some(SignatureInfo {
                label,
                documentation: markup(item.get("documentation")),
                parameters,
            })
        })
        .take(16)
        .collect();
    if signatures.is_empty() {
        return None;
    }
    let active_signature = result
        .get("activeSignature")
        .and_then(Value::as_u64)
        .map_or(0, |n| n as usize)
        .min(signatures.len() - 1);
    let active_parameter = result
        .get("activeParameter")
        .or_else(|| {
            result.get("signatures")?.as_array()?.get(active_signature)?.get("activeParameter")
        })
        .and_then(Value::as_u64)
        .map_or(0, |n| n as usize);
    Some(SignatureHelp { signatures, active_signature, active_parameter })
}

fn parameters(label: &str, list: &[Value]) -> Option<Vec<SignatureParameter>> {
    let mut cursor = 0;
    list.iter()
        .map(|parameter| {
            let (text, range) = match parameter.get("label")? {
                Value::String(text) => {
                    let start = label.get(cursor..)?.find(text).map(|at| cursor + at)?;
                    cursor = start + text.len();
                    (text.clone(), Some(start..cursor))
                }
                Value::Array(bounds) => {
                    let from = bounds.first()?.as_u64()? as usize;
                    let to = bounds.get(1)?.as_u64()? as usize;
                    let (start, end) = (utf16_byte(label, from)?, utf16_byte(label, to)?);
                    cursor = end;
                    (label.get(start..end)?.to_owned(), Some(start..end))
                }
                _ => return None,
            };
            Some(SignatureParameter {
                label: text,
                documentation: markup(parameter.get("documentation")),
                range,
            })
        })
        .collect()
}

fn utf16_byte(text: &str, offset: usize) -> Option<usize> {
    let mut units = 0;
    for (at, ch) in text.char_indices() {
        if units == offset {
            return Some(at);
        }
        units += ch.len_utf16();
        if units > offset {
            return None;
        }
    }
    (units == offset).then_some(text.len())
}

#[cfg(test)]
#[path = "signature_tests.rs"]
mod tests;
