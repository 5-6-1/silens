//! Small protocol readers for signature help, inlay hints and completion snippets.
//!
//! Each reader keeps the server's text intact and turns only the parts silens can honour into
//! plain values, so a malformed entry costs one field rather than the whole response.

use super::documents::offset_at;
use serde_json::Value;

fn markup(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Object(map)) => {
            map.get("value").and_then(Value::as_str).unwrap_or("").to_owned()
        }
        _ => String::new(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SignatureInfo {
    pub(crate) label: String,
    pub(crate) documentation: String,
    pub(crate) parameters: Vec<(String, String)>,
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
                .and_then(|list| {
                    list.iter()
                        .map(|parameter| {
                            let label = match parameter.get("label")? {
                                Value::String(text) => text.clone(),
                                Value::Array(bounds) => {
                                    let from = bounds.first()?.as_u64()? as usize;
                                    let to = bounds.get(1)?.as_u64()? as usize;
                                    label.chars().skip(from).take(to.saturating_sub(from)).collect()
                                }
                                _ => return None,
                            };
                            Some((label, markup(parameter.get("documentation"))))
                        })
                        .collect::<Option<Vec<_>>>()
                })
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct InlayHint {
    pub(crate) byte: usize,
    pub(crate) text: String,
    pub(crate) kind: u8,
    pub(crate) padding_left: bool,
    pub(crate) padding_right: bool,
    pub(crate) tooltip: Option<String>,
}

/// Read `textDocument/inlayHint` labels against the text that was requested.
pub(crate) fn inlay_hints(result: &Value, text: &str) -> Vec<InlayHint> {
    let mut out = Vec::new();
    let Some(items) = result.as_array() else { return out };
    for item in items {
        let Some(position) = item.get("position") else { continue };
        let Some(line) = position.get("line").and_then(Value::as_u64) else { continue };
        let Some(character) = position.get("character").and_then(Value::as_u64) else { continue };
        let label = match item.get("label") {
            Some(Value::String(text)) => text.clone(),
            Some(Value::Array(parts)) => parts
                .iter()
                .filter_map(|part| part.get("value").and_then(Value::as_str))
                .collect::<String>(),
            _ => continue,
        };
        if label.is_empty() {
            continue;
        }
        let tooltip = item.get("tooltip").and_then(|tip| match tip {
            Value::String(text) => Some(text.clone()),
            Value::Object(_) => {
                let text = markup(Some(tip));
                (!text.is_empty()).then_some(text)
            }
            _ => None,
        });
        out.push(InlayHint {
            byte: offset_at(text, line as usize, character as usize),
            text: label,
            kind: item.get("kind").and_then(Value::as_u64).unwrap_or(1) as u8,
            padding_left: item.get("paddingLeft").and_then(Value::as_bool).unwrap_or(false),
            padding_right: item.get("paddingRight").and_then(Value::as_bool).unwrap_or(false),
            tooltip,
        });
        if out.len() >= 4_000 {
            break;
        }
    }
    out.sort_by(|a, b| a.byte.cmp(&b.byte).then_with(|| a.text.cmp(&b.text)));
    out.dedup_by(|a, b| a.byte == b.byte && a.text == b.text);
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Snippet {
    pub(crate) text: String,
    /// The first positive tab stop: `(start, end)` byte offsets inside `text`.
    pub(crate) selection: Option<(usize, usize)>,
    /// Every tab stop and mirror occurrence, in expansion order.
    pub(crate) stops: Vec<SnippetStop>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SnippetStop {
    pub(crate) index: usize,
    pub(crate) start: usize,
    pub(crate) end: usize,
    /// The first occurrence owns the value; later occurrences only mirror it.
    pub(crate) primary: bool,
}

/// Expand the subset of LSP snippets language servers use for ordinary completions: tab stops,
/// placeholders, choices and escaped dollars. Unknown variables become empty text.
pub(crate) fn expand_snippet(source: &str) -> Snippet {
    struct Parser<'a> {
        chars: std::iter::Peekable<std::str::Chars<'a>>,
        out: String,
        stops: Vec<SnippetStop>,
        values: Vec<Option<String>>,
    }

    impl Parser<'_> {
        fn digits(&mut self) -> usize {
            let mut value: usize = 0;
            while let Some(ch) = self.chars.peek().copied() {
                let Some(digit) = ch.to_digit(10) else { break };
                self.chars.next();
                value = value.saturating_mul(10).saturating_add(digit as usize);
            }
            value
        }

        fn body(&mut self, stop: Option<usize>) {
            let start = self.out.len();
            let mut depth = 0usize;
            while let Some(ch) = self.chars.next() {
                match ch {
                    '\\' => {
                        if let Some(escaped) = self.chars.next() {
                            self.out.push(escaped);
                        }
                    }
                    '$' => self.dollar(),
                    '{' if stop.is_some() => {
                        depth += 1;
                        self.out.push(ch);
                    }
                    '}' if stop.is_some() && depth > 0 => {
                        depth -= 1;
                        self.out.push(ch);
                    }
                    '}' if stop.is_some() => break,
                    other => self.out.push(other),
                }
            }
            if let Some(index) = stop {
                self.stops.push(SnippetStop { index, start, end: self.out.len(), primary: true });
            }
        }

        fn dollar(&mut self) {
            let Some(next) = self.chars.peek().copied() else {
                self.out.push('$');
                return;
            };
            if next.is_ascii_digit() {
                let index = self.digits();
                self.tabstop(index);
            } else if next == '{' {
                self.chars.next();
                let Some(first) = self.chars.peek().copied() else {
                    self.out.push('{');
                    return;
                };
                if first.is_ascii_digit() {
                    let index = self.digits();
                    match self.chars.next() {
                        Some(':') => {
                            let start = self.out.len();
                            self.body(Some(index));
                            let end = self.out.len();
                            if index > 0 {
                                self.values.resize(index + 1, None);
                                self.values[index] = Some(self.out[start..end].to_owned());
                            }
                        }
                        Some('|') => {
                            let start = self.out.len();
                            let mut first = true;
                            while let Some(ch) = self.chars.next() {
                                match ch {
                                    '\\' => {
                                        if first {
                                            if let Some(escaped) = self.chars.next() {
                                                self.out.push(escaped);
                                            }
                                        } else {
                                            self.chars.next();
                                        }
                                    }
                                    '|' if self.chars.peek() == Some(&'}') => {
                                        self.chars.next();
                                        break;
                                    }
                                    ',' if first => first = false,
                                    '|' | ',' => {}
                                    other if first => self.out.push(other),
                                    _ => {}
                                }
                            }
                            let end = self.out.len();
                            self.stops.push(SnippetStop { index, start, end, primary: true });
                            if index > 0 {
                                self.values.resize(index + 1, None);
                                self.values[index] = Some(self.out[start..end].to_owned());
                            }
                        }
                        Some('}') => {
                            self.tabstop(index);
                        }
                        _ => {}
                    }
                } else {
                    // Variables and transformations: none are defined by this client, so their
                    // expansion is empty and parsing resumes after the closing brace.
                    for ch in self.chars.by_ref() {
                        if ch == '}' {
                            break;
                        }
                    }
                }
            } else if next == '_' {
                self.digits();
            } else {
                self.out.push('$');
            }
        }

        /// A bare `$n`: the first occurrence is where it gets typed, later ones mirror its text.
        fn tabstop(&mut self, index: usize) {
            if index > 0 {
                if let Some(Some(text)) = self.values.get(index) {
                    let text = text.clone();
                    let at = self.out.len();
                    self.out.push_str(&text);
                    self.stops.push(SnippetStop {
                        index,
                        start: at,
                        end: self.out.len(),
                        primary: false,
                    });
                    return;
                }
                self.values.resize(index + 1, None);
                self.values[index] = Some(String::new());
            }
            let at = self.out.len();
            self.stops.push(SnippetStop { index, start: at, end: at, primary: true });
        }
    }

    let mut parser = Parser {
        chars: source.chars().peekable(),
        out: String::new(),
        stops: Vec::new(),
        values: Vec::new(),
    };
    parser.body(None);
    let Parser { out, stops, .. } = parser;
    let selection = stops
        .iter()
        .filter(|stop| stop.index > 0 && stop.primary)
        .min_by_key(|stop| stop.index)
        .or_else(|| stops.iter().find(|stop| stop.index == 0))
        .map(|stop| (stop.start, stop.end));
    Snippet { text: out, selection, stops }
}

/// Plain text for a completion: format 2 snippets expand, format 1 text is already final.
pub(crate) fn expand_completion(insert: &str, format: u64) -> Snippet {
    if format == 2 {
        expand_snippet(insert)
    } else {
        let caret = insert.len();
        Snippet { text: insert.to_owned(), selection: Some((caret, caret)), stops: Vec::new() }
    }
}

#[cfg(test)]
#[path = "features_tests.rs"]
mod tests;
