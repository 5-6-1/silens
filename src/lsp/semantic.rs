//! Rust semantic tokens: legend negotiation, range validation and theme-aware recolouring.
//!
//! Only rust-analyzer's standard legend and `textDocument/semanticTokens/full` are used. The
//! server's token indices are names from its negotiated legend, never assumed positions.

use egui::Color32;
use egui::text::{ByteIndex, LayoutJob, LayoutSection};
use serde_json::Value;
use std::sync::Arc;

use crate::theme::Palette;

/// A small set of roles the editor can colour consistently across themes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SemanticRole {
    Keyword,
    Type,
    Function,
    Method,
    Parameter,
    Property,
    Variable,
    Constant,
    Macro,
    Attribute,
    Comment,
    String,
    Number,
}

impl SemanticRole {
    pub(crate) fn from_legend(name: &str) -> Option<Self> {
        Some(match name {
            "keyword" | "selfKeyword" | "selfTypeKeyword" => Self::Keyword,
            "type" | "struct" | "enum" | "union" | "interface" | "typeAlias" | "typeParameter"
            | "generic" | "builtinType" | "namespace" => Self::Type,
            "function" => Self::Function,
            "method" => Self::Method,
            "parameter" => Self::Parameter,
            "property" => Self::Property,
            "variable" => Self::Variable,
            "enumMember" | "const" | "boolean" | "static" => Self::Constant,
            "macro" | "procMacro" => Self::Macro,
            "decorator" | "attribute" | "builtinAttribute" | "derive" | "deriveHelper" => {
                Self::Attribute
            }
            "comment" => Self::Comment,
            "string" => Self::String,
            "number" => Self::Number,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SemanticSpan {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) role: SemanticRole,
}

#[derive(Debug, Default)]
pub(crate) struct SemanticOverlay {
    pub(crate) spans: Vec<SemanticSpan>,
}

pub(crate) type SharedOverlay = Arc<SemanticOverlay>;
#[cfg(test)]
pub(crate) fn test_overlay(spans: &[(usize, usize, SemanticRole)]) -> SharedOverlay {
    let spans = spans.iter().map(|&(start, end, role)| SemanticSpan { start, end, role }).collect();
    Arc::new(SemanticOverlay { spans })
}

pub(crate) const TOKEN_TYPES: &[&str] = &[
    "namespace",
    "type",
    "class",
    "enum",
    "interface",
    "struct",
    "typeParameter",
    "parameter",
    "variable",
    "property",
    "enumMember",
    "event",
    "function",
    "method",
    "macro",
    "keyword",
    "modifier",
    "comment",
    "string",
    "number",
    "regexp",
    "operator",
    "decorator",
];

pub(crate) const TOKEN_MODIFIERS: &[&str] = &[
    "declaration",
    "definition",
    "readonly",
    "static",
    "deprecated",
    "abstract",
    "async",
    "modification",
    "documentation",
    "defaultLibrary",
];

/// Only the built-in Rust analyzer participates in semantic colouring.
pub(crate) fn is_rust_analyzer(language: &str, command: &str) -> bool {
    if language != "rust" {
        return false;
    }
    let Ok((program, _)) = super::config::split_command(command) else { return false };
    std::path::Path::new(&program)
        .file_stem()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.eq_ignore_ascii_case("rust-analyzer"))
}

/// Read the server legend only when full tokens are advertised and every entry is a string.
pub(crate) fn legend(capabilities: &Value) -> Option<Vec<String>> {
    let provider = capabilities.get("semanticTokensProvider")?;
    let full = provider.get("full")?;
    if full.is_null() || full == &Value::Bool(false) {
        return None;
    }
    if !full.is_boolean() && !full.is_object() {
        return None;
    }
    let types = provider.get("legend")?.get("tokenTypes")?.as_array()?;
    let types: Option<Vec<String>> =
        types.iter().map(|name| name.as_str().map(str::to_owned)).collect();
    types.filter(|names| !names.is_empty())
}

/// Decode the relative UTF-16 token stream against the exact document text it describes.
pub(crate) fn decode(data: &[u32], text: &str, legend: &[String]) -> Vec<SemanticSpan> {
    let mut lines = Vec::new();
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        let content = line.strip_suffix('\n').unwrap_or(line);
        let content = content.strip_suffix('\r').unwrap_or(content);
        lines.push((start, content));
        start += line.len();
    }
    let mut spans = Vec::new();
    let mut line = 0usize;
    let mut utf16 = 0usize;
    let (chunks, remainder) = data.as_chunks::<5>();
    for token in chunks {
        let (delta_line, delta_start, length, kind) =
            (token[0] as usize, token[1] as usize, token[2] as usize, token[3] as usize);
        if delta_line > 0 {
            line = line.saturating_add(delta_line);
            utf16 = delta_start;
        } else {
            utf16 = utf16.saturating_add(delta_start);
        }
        let Some(role) = legend.get(kind).and_then(|name| SemanticRole::from_legend(name)) else {
            continue;
        };
        let Some((line_start, content)) = lines.get(line) else { continue };
        let Some(start) = utf16_to_byte(content, utf16) else { continue };
        let Some(end) = utf16_to_byte(content, utf16.saturating_add(length)) else { continue };
        if end > start {
            spans.push(SemanticSpan { start: line_start + start, end: line_start + end, role });
        }
    }
    if remainder.is_empty() { spans } else { Vec::new() }
}

fn utf16_to_byte(text: &str, column: usize) -> Option<usize> {
    let mut units = 0;
    for (byte, ch) in text.char_indices() {
        if units == column {
            return Some(byte);
        }
        units += ch.len_utf16();
        if units > column {
            return None;
        }
    }
    (units == column).then_some(text.len())
}

/// Recolour the parts of `job` covered by semantic spans. All other sections keep syntax colour.
pub(crate) fn apply(
    job: &mut LayoutJob, row_start: usize, text: &str, overlay: &SemanticOverlay, palette: Palette,
) {
    if overlay.spans.is_empty() || text.is_empty() {
        return;
    }
    let row_end = row_start.saturating_add(text.len());
    let first = overlay.spans.partition_point(|span| span.end <= row_start);
    let spans = &overlay.spans[first..];
    if spans.first().is_none_or(|span| span.start >= row_end) {
        return;
    }
    let mut sections: Vec<LayoutSection> = Vec::with_capacity(job.sections.len() + spans.len());
    for section in &job.sections {
        let start = section.byte_range.start.0;
        let end = section.byte_range.end.0.min(text.len());
        let mut at = start;
        for span in spans.iter().take_while(|span| span.start < row_end) {
            if span.end <= row_start || span.end <= start {
                continue;
            }
            let span_start = span.start.max(row_start).saturating_sub(row_start);
            let span_end = span.end.min(row_end).saturating_sub(row_start);
            let (from, to) = (span_start.max(start), span_end.min(end));
            if from >= to || to <= at {
                continue;
            }
            if from > at {
                sections.push(plain(section, at, from));
            }
            let mut format = section.format.clone();
            format.color = semantic_color(palette, span.role);
            sections.push(LayoutSection {
                leading_space: 0.0,
                wrap_indent: 0.0,
                byte_range: ByteIndex(from)..ByteIndex(to),
                format,
            });
            at = to;
        }
        if at < end {
            sections.push(plain(section, at, end));
        }
    }
    job.sections = sections;
}

fn plain(section: &LayoutSection, from: usize, to: usize) -> LayoutSection {
    LayoutSection {
        leading_space: 0.0,
        wrap_indent: 0.0,
        byte_range: ByteIndex(from)..ByteIndex(to),
        format: section.format.clone(),
    }
}

pub(crate) fn semantic_color(palette: Palette, role: SemanticRole) -> Color32 {
    palette.semantic_color(role)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_legend() -> Vec<String> {
        ["keyword", "parameter", "property", "rustUnknown"].map(str::to_owned).to_vec()
    }

    #[test]
    fn only_the_builtin_rust_analyzer_is_coloured() {
        assert!(is_rust_analyzer("rust", "rust-analyzer"));
        assert!(is_rust_analyzer("rust", r#""C:\Tools\rust-analyzer.exe" --stdio"#));
        assert!(!is_rust_analyzer("python", "rust-analyzer"));
        assert!(!is_rust_analyzer("rust", "my-rust-analyzer-wrapper"));
    }

    #[test]
    fn a_full_legend_is_required_and_names_are_matched_not_positions() {
        let real = serde_json::json!({
            "semanticTokensProvider": {
                "full": {"delta": true},
                "legend": {"tokenTypes": ["keyword", "parameter", "property"], "tokenModifiers": []}
            }
        });
        let names = legend_from(&real).unwrap();
        assert_eq!(names, ["keyword", "parameter", "property"]);
        assert_eq!(SemanticRole::from_legend("parameter"), Some(SemanticRole::Parameter));
        assert_eq!(SemanticRole::from_legend("selfTypeKeyword"), Some(SemanticRole::Keyword));
        assert_eq!(SemanticRole::from_legend("operator"), None);
        let range_only = serde_json::json!({
            "semanticTokensProvider": {"full": false, "legend": {"tokenTypes": ["keyword"]}}
        });
        assert!(legend_from(&range_only).is_none());
        let wrong = serde_json::json!({
            "semanticTokensProvider": {"full": true, "legend": {"tokenTypes": ["keyword", 3]}}
        });
        assert!(legend_from(&wrong).is_none());
    }

    fn legend_from(capabilities: &Value) -> Option<Vec<String>> {
        legend(capabilities)
    }

    #[test]
    fn relative_tokens_use_utf16_columns_and_survive_emoji() {
        let text = "fn main() {\n    let s = \"😀\";\n}\n";
        let data = [
            0, 0, 2, 0, 0, // fn
            1, 4, 3, 0, 0, // let on the next line
            0, 4, 1, 1, 0, // s
            0, 5, 2, 2, 0, // the emoji counts as two UTF-16 units
            0, 3, 1, 0, 0, // a later token after the emoji
            0, 0, 1, 3, 0, // unknown kind is ignored
        ];
        let spans = decode(&data, text, &test_legend());
        assert_eq!(spans.len(), 5);
        assert_eq!(&text[spans[0].start..spans[0].end], "fn");
        assert_eq!(spans[0].role, SemanticRole::Keyword);
        assert_eq!(&text[spans[1].start..spans[1].end], "let");
        assert_eq!(&text[spans[2].start..spans[2].end], "s");
        assert_eq!(spans[2].role, SemanticRole::Parameter);
        assert_eq!(&text[spans[3].start..spans[3].end], "😀");
        assert_eq!(spans[3].role, SemanticRole::Property);
        assert_eq!(&text[spans[4].start..spans[4].end], ";");
    }

    #[test]
    fn malformed_streams_and_split_surrogates_are_rejected() {
        let text = "let x = \"😀\";\n";
        assert!(decode(&[0, 0, 1, 0], text, &test_legend()).is_empty());
        let split = [0, 9, 1, 1]; // the range ends inside the surrogate pair
        assert!(decode(&split, text, &test_legend()).is_empty());
    }

    #[test]
    fn recolouring_keeps_syntax_sections_outside_the_token() {
        let palette = Palette::dark();
        let mut job = egui::text::LayoutJob::default();
        let format = egui::TextFormat { color: Color32::RED, ..Default::default() };
        job.append("let ", 0.0, format.clone());
        job.append("value = 1;", 0.0, format);
        let overlay = SemanticOverlay {
            spans: vec![SemanticSpan { start: 4, end: 9, role: SemanticRole::Parameter }],
        };
        apply(&mut job, 0, "let value = 1;", &overlay, palette);
        let coloured = |text: &str| {
            let at = job.text.find(text).unwrap();
            let section = job
                .sections
                .iter()
                .find(|section| section.byte_range.start.0 <= at && at < section.byte_range.end.0)
                .unwrap();
            (section.format.color, &job.text[section.byte_range.start.0..section.byte_range.end.0])
        };
        assert_eq!(coloured("value"), (semantic_color(palette, SemanticRole::Parameter), "value"));
        assert_eq!(coloured("let"), (Color32::RED, "let "));
        assert_eq!(coloured("1"), (Color32::RED, " = 1;"));
    }
}
