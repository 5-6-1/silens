//! Diagnostics and related information parsed from server notifications.

use super::offset_at;
use serde_json::Value;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Related {
    pub(crate) path: Option<PathBuf>,
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) end_line: usize,
    pub(crate) end_column: usize,
    pub(crate) message: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Diagnostic {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) end_line: usize,
    pub(crate) end_column: usize,
    /// Byte offsets in the version of the document the server was describing.
    pub(crate) start_byte: usize,
    pub(crate) end_byte: usize,
    pub(crate) severity: u8,
    pub(crate) message: String,
    pub(crate) source: String,
    pub(crate) code: Option<String>,
    pub(crate) code_href: Option<String>,
    pub(crate) tags: u8,
    pub(crate) related: Vec<Related>,
    /// The server's original object, needed when asking for quick fixes.
    pub(crate) raw: Option<Value>,
}

impl Diagnostic {
    pub(crate) fn from_lsp(value: &Value, text: Option<&str>) -> Option<Self> {
        let range = value.get("range")?;
        let start = range.get("start")?;
        let end = range.get("end")?;
        let line = start.get("line")?.as_u64()? as usize;
        let column = start.get("character")?.as_u64()? as usize;
        let end_line = end.get("line").and_then(Value::as_u64).map_or(line, |n| n as usize);
        let end_column = end.get("character").and_then(Value::as_u64).unwrap_or(0) as usize;
        let (start_byte, end_byte) = text.map_or((0, 0), |text| {
            let from = offset_at(text, line, column);
            (from, offset_at(text, end_line, end_column).max(from))
        });
        let code = value.get("code").and_then(|code| match code {
            Value::String(text) => Some(text.clone()),
            Value::Number(number) => Some(number.to_string()),
            _ => None,
        });
        let code_href = value
            .get("codeDescription")
            .and_then(|d| d.get("href"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        let related = value
            .get("relatedInformation")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(related).take(20).collect())
            .unwrap_or_default();
        Some(Self {
            line,
            column,
            end_line: end_line.max(line),
            end_column,
            start_byte,
            end_byte,
            severity: value.get("severity").and_then(Value::as_u64).unwrap_or(1) as u8,
            message: value.get("message").and_then(Value::as_str).unwrap_or("").to_owned(),
            source: value.get("source").and_then(Value::as_str).unwrap_or("").to_owned(),
            code,
            code_href,
            tags: value.get("tags").and_then(Value::as_u64).unwrap_or(0) as u8,
            related,
            raw: Some(value.clone()),
        })
    }
    pub(crate) fn is_error(&self) -> bool {
        self.severity <= 1
    }
    pub(crate) fn is_warning(&self) -> bool {
        self.severity == 2
    }
    pub(crate) fn is_unnecessary(&self) -> bool {
        self.tags & 1 != 0
    }
    pub(crate) fn is_deprecated(&self) -> bool {
        self.tags & 2 != 0
    }
    pub(crate) fn code_label(&self) -> String {
        self.code.as_deref().unwrap_or("").to_owned()
    }
}

fn related(value: &Value) -> Option<Related> {
    let location = value.get("location")?;
    let range = location.get("range")?;
    let start = range.get("start")?;
    let end = range.get("end")?;
    let line = start.get("line")?.as_u64()? as usize;
    Some(Related {
        path: location
            .get("uri")
            .and_then(Value::as_str)
            .and_then(super::super::client::path_from_uri),
        line,
        column: start.get("character")?.as_u64()? as usize,
        end_line: end.get("line").and_then(Value::as_u64).map_or(line, |n| n as usize),
        end_column: end.get("character").and_then(Value::as_u64).unwrap_or(0) as usize,
        message: value.get("message").and_then(Value::as_str).unwrap_or("").to_owned(),
    })
}
