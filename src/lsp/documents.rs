//! Text positions and diagnostics shared by every language server.
//!
//! LSP counts UTF-16 code units per line; silens counts UTF-8 bytes. Conversions live here so
//! CJK, CRLF and astral characters never drift a squiggle or an edit onto the wrong word.

use serde_json::Value;

#[path = "diagnostics.rs"]
mod diagnostics;

pub(crate) use diagnostics::Diagnostic;

/// Byte offset of a `(line, utf16-column)` position, clamped to the text.
pub(crate) fn offset_at(text: &str, line: usize, character: usize) -> usize {
    let mut offset = 0usize;
    let mut current_line = 0usize;
    while current_line < line {
        match text[offset..].find('\n') {
            Some(newline) => {
                offset += newline + 1;
                current_line += 1;
            }
            None => return text.len(),
        }
    }
    let line_end = text[offset..].find('\n').map_or(text.len(), |n| offset + n);
    let mut units = 0usize;
    for (at, ch) in text[offset..line_end].char_indices() {
        if units >= character {
            return offset + at;
        }
        let width = ch.len_utf16();
        if units + width > character {
            return offset + at;
        }
        units += width;
    }
    line_end
}

/// `(line, utf16-column)` for a byte offset, clamped to a boundary.
pub(crate) fn position_of(text: &str, byte: usize) -> (usize, usize) {
    let byte = byte.min(text.len());
    let mut byte = byte;
    while !text.is_char_boundary(byte) {
        byte -= 1;
    }
    let before = &text[..byte];
    let line_start = before.rfind('\n').map_or(0, |n| n + 1);
    let line = before.bytes().filter(|b| *b == b'\n').count();
    let column = before[line_start..].chars().map(char::len_utf16).sum();
    (line, column)
}

/// One incremental `didChange` replacing the span between two versions of a document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Change {
    pub(crate) start: (usize, usize),
    pub(crate) end: (usize, usize),
    pub(crate) text: String,
}

/// Express the difference between the last sent text and the current buffer as one ranged edit.
///
/// Servers such as rust-analyzer advertise incremental synchronization and do not accept a
/// range-less replacement. Trimming the shared prefix and suffix keeps the change local and
/// leaves all positions in UTF-16 code units of the previously sent version.
pub(crate) fn incremental_change(old: &str, new: &str) -> Option<Change> {
    if old == new {
        return None;
    }
    let mut prefix = 0;
    for (before, after) in old.char_indices().zip(new.char_indices()) {
        if before.1 != after.1 {
            break;
        }
        prefix = before.0 + before.1.len_utf8();
    }
    let mut suffix = 0;
    for (before, after) in old[prefix..].chars().rev().zip(new[prefix..].chars().rev()) {
        if before != after {
            break;
        }
        suffix += before.len_utf8();
    }
    let old_end = old.len() - suffix;
    let new_end = new.len() - suffix;
    Some(Change {
        start: position_of(old, prefix),
        end: position_of(old, old_end),
        text: new[prefix..new_end].to_owned(),
    })
}

/// The last position that addresses a character or the end of the last line.
///
/// `lines().count()` is not an LSP line number: a document ending without a newline has that
/// many lines, numbered from zero, so requesting through `count()` asks for one line past the
/// file. Ending without a newline keeps the line, and ending with CRLF drops both the line break
/// and the stray carriage return from the column count.
pub(crate) fn end_position(text: &str) -> (usize, usize) {
    let body = text.strip_suffix('\n').unwrap_or(text);
    let body = body.strip_suffix('\r').unwrap_or(body);
    position_of(body, body.len())
}

/// Render markdown-ish server documentation as readable plain text. Keeps content, drops the
/// loudest syntax; a full renderer would be overkill for a hover card.
#[cfg(test)]
pub(crate) fn plain_markup(text: &str) -> String {
    let mut out = String::new();
    let mut in_code = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if !in_code {
            let trimmed = line.trim_start();
            let without_heading = trimmed.trim_start_matches('#').trim_start();
            let mut clean = String::new();
            let mut chars = without_heading.chars().peekable();
            while let Some(ch) = chars.next() {
                match ch {
                    '*' | '`' => {}
                    '[' => {
                        let label: String = chars.by_ref().take_while(|c| *c != ']').collect();
                        if chars.peek() == Some(&'(') {
                            for c in chars.by_ref() {
                                if c == ')' {
                                    break;
                                }
                            }
                        }
                        clean.push_str(&label);
                    }
                    other => clean.push(other),
                }
            }
            out.push_str(clean.trim_end());
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    if out.len() > 8000 {
        let mut cut = 8000;
        while !out.is_char_boundary(cut) {
            cut -= 1;
        }
        out.truncate(cut);
        out.push_str("\n…");
    }
    out.trim_end().to_owned()
}

/// Hover text in the markup the server sent, ready for the rich Markdown card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HoverContent {
    pub(crate) markdown: String,
}

/// Turn hover contents (`MarkupContent`, `MarkedString`, arrays) into Markdown.
pub(crate) fn hover_content(hover: &Value) -> HoverContent {
    let markdown = hover.get("contents").map_or_else(String::new, |contents| {
        let one = |value: &Value| -> String {
            match value {
                Value::String(text) => text.clone(),
                Value::Object(map) => {
                    if let Some(language) = map.get("language").and_then(Value::as_str) {
                        let code = map.get("value").and_then(Value::as_str).unwrap_or("");
                        format!("```{language}\n{code}\n```")
                    } else {
                        let value = map.get("value").and_then(Value::as_str).unwrap_or("");
                        if map.get("kind").and_then(Value::as_str) == Some("plaintext") {
                            format!("```text\n{value}\n```")
                        } else {
                            value.to_owned()
                        }
                    }
                }
                _ => String::new(),
            }
        };
        match contents {
            Value::Array(items) => {
                items.iter().map(one).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n\n")
            }
            other => one(other),
        }
    });
    HoverContent { markdown }
}

/// Plain-text projection of hover content, used in tests and compact contexts.
#[cfg(test)]
pub(crate) fn hover_text(hover: &Value) -> String {
    plain_markup(&hover_content(hover).markdown)
}

/// One completion item, already flattened to what the UI needs.
#[derive(Clone, Debug)]
pub(crate) struct Completion {
    pub(crate) label: String,
    pub(crate) detail: String,
    pub(crate) label_detail: String,
    pub(crate) label_description: String,
    pub(crate) insert: String,
    pub(crate) documentation: String,
    pub(crate) insert_format: u64,
    pub(crate) sort_text: Option<String>,
    pub(crate) additional_edits: Vec<Value>,
    pub(crate) command: Option<Value>,
    /// The original server item, sent back to `completionItem/resolve` unchanged.
    pub(crate) raw: Value,
    /// The range a `textEdit` asks us to replace, as `(line, utf16 column)` pairs.
    pub(crate) replace: Option<((usize, usize), (usize, usize))>,
}

pub(crate) fn completions(response: &Value) -> Vec<Completion> {
    let items = response
        .get("items")
        .and_then(Value::as_array)
        .or_else(|| response.as_array())
        .cloned()
        .unwrap_or_default();
    items
        .iter()
        .filter_map(|item| {
            let label = item.get("label")?.as_str()?.to_owned();
            let insert = item
                .get("textEdit")
                .and_then(|edit| edit.get("newText"))
                .or_else(|| item.get("insertText"))
                .and_then(Value::as_str)
                .unwrap_or(&label)
                .to_owned();
            let insert_format = item.get("insertTextFormat").and_then(Value::as_u64).unwrap_or(1);
            let detail = item.get("detail").and_then(Value::as_str).unwrap_or("").to_owned();
            let label_details = item.get("labelDetails");
            let label_detail = label_details
                .and_then(|d| d.get("detail"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let label_description = label_details
                .and_then(|d| d.get("description"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let documentation = item
                .get("documentation")
                .and_then(|doc| doc.as_str().or_else(|| doc.get("value").and_then(Value::as_str)))
                .unwrap_or("")
                .to_owned();
            let sort_text = item.get("sortText").and_then(Value::as_str).map(str::to_owned);
            let additional_edits = item
                .get("additionalTextEdits")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let command = item.get("command").filter(|c| !c.is_null()).cloned();
            // Servers that send a textEdit own the replacement range: a member completing
            // after `foo.` must replace only the word after the dot, and a path completion
            // may replace a quoted string the identifier scan would never see.
            let replace = item
                .get("textEdit")
                .and_then(|edit| {
                    // `InsertReplaceEdit` carries both; without insert/replace support the
                    // replace range is the one that leaves no tail of the old word behind.
                    let range = edit
                        .get("range")
                        .or_else(|| edit.get("replace"))
                        .or_else(|| edit.get("insert"));
                    Some((range?, edit.get("newText")?.as_str()?))
                })
                .and_then(|(range, _)| {
                    let start = range.get("start")?;
                    let end = range.get("end")?;
                    Some((
                        (
                            start.get("line")?.as_u64()? as usize,
                            start.get("character")?.as_u64()? as usize,
                        ),
                        (
                            end.get("line")?.as_u64()? as usize,
                            end.get("character")?.as_u64()? as usize,
                        ),
                    ))
                });
            Some(Completion {
                label,
                detail,
                label_detail,
                label_description,
                insert,
                // Keep Markdown for the rich documentation card; fall back to plain extraction
                // only for servers that send raw strings containing markup.
                documentation,
                insert_format,
                sort_text,
                additional_edits,
                command,
                raw: item.clone(),
                replace,
            })
        })
        .take(200)
        .collect()
}

/// The byte span a completion replaces, widened to the whole identifier that surrounds it.
///
/// Many servers report a `textEdit` for only the prefix before the caret (or an insert range
/// that stops there). Accepting it mid-word would leave the rest of the old identifier after the
/// completion — `greetingreeting` — so the span grows over the word on both sides. A range that
/// touches no identifier characters, such as a path inside quotes, stays exactly as reported.
pub(crate) fn completion_range(text: &str, mut start: usize, mut end: usize) -> (usize, usize) {
    let is_word = |ch: char| ch.is_alphanumeric() || ch == '_';
    start = start.min(text.len());
    end = end.min(text.len()).max(start);
    let identifier =
        text[start..end].chars().any(is_word) || text[end..].chars().next().is_some_and(is_word);
    if !identifier {
        return (start, end);
    }
    while let Some(ch) = text[..start].chars().next_back()
        && is_word(ch)
    {
        start -= ch.len_utf8();
    }
    while let Some(ch) = text[end..].chars().next()
        && is_word(ch)
    {
        end += ch.len_utf8();
    }
    (start, end)
}

#[cfg(test)]
#[path = "documents_tests.rs"]
mod tests;
