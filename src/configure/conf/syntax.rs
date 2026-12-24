//! Value literals: the small typed grammar read by `parse`.

#[derive(Clone, Debug)]
pub(super) enum Base {
    Bool(bool),
    Number(f64),
    Quoted(String),
    Bare(String),
    Array(Vec<String>),
}

/// The value literal, offsets of its trimmed span inside `rest`, and its bytes.
pub(crate) fn value_token(rest: &str) -> Result<(&str, usize, usize), String> {
    let start =
        rest.find(|ch: char| !ch.is_whitespace()).ok_or_else(|| "missing value".to_owned())?;
    let bytes = rest.as_bytes();
    let mut in_string = false;
    let mut escaped = false;
    let mut end = rest.len();
    for (index, byte) in bytes.iter().enumerate().skip(start) {
        let ch = *byte as char;
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
        } else if ch == '"' {
            in_string = true;
        } else if ch == '#' {
            end = index;
            break;
        }
    }
    let raw = rest[start..end].trim_end();
    if raw.is_empty() {
        return Err("missing value".to_owned());
    }
    Ok((raw, start, start + raw.len()))
}

pub(super) fn parse_base(raw: &str) -> Result<Base, String> {
    if raw.starts_with('"') {
        return parse_quoted(raw).map(Base::Quoted);
    }
    if raw.starts_with('[') {
        return parse_array(raw).map(Base::Array);
    }
    if raw.contains('"') || raw.contains('[') || raw.contains(']') {
        return Err("unexpected quote or bracket in a bare value".to_owned());
    }
    if raw == "true" {
        return Ok(Base::Bool(true));
    }
    if raw == "false" {
        return Ok(Base::Bool(false));
    }
    if let Some(number) = number(raw) {
        return Ok(Base::Number(number));
    }
    Ok(Base::Bare(raw.to_owned()))
}

fn number(raw: &str) -> Option<f64> {
    let bytes = raw.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let mut seen_digit = false;
    for (index, &byte) in bytes.iter().enumerate() {
        match byte {
            b'0'..=b'9' => seen_digit = true,
            b'+' | b'-' if index == 0 => {}
            b'.' | b'e' | b'E' => {}
            b'+' | b'-' => {}
            _ => return None,
        }
    }
    if !seen_digit {
        return None;
    }
    let value: f64 = raw.parse().ok()?;
    value.is_finite().then_some(value)
}

fn parse_quoted(raw: &str) -> Result<String, String> {
    let body = raw.strip_prefix('"').ok_or_else(|| "expected a quoted string".to_owned())?;
    let mut text = String::new();
    let mut chars = body.char_indices();
    while let Some((index, ch)) = chars.next() {
        match ch {
            '"' => {
                if !body[index + 1..].trim().is_empty() {
                    return Err("unexpected text after a quoted string".to_owned());
                }
                return Ok(text);
            }
            '\\' => match chars.next().map(|(_, ch)| ch) {
                Some('"') => text.push('"'),
                Some('\\') => text.push('\\'),
                Some('n') => text.push('\n'),
                Some('t') => text.push('\t'),
                Some(other) => return Err(format!("unknown escape `\\{other}` in a string")),
                None => return Err("the string ends in an escape".to_owned()),
            },
            '\n' | '\r' => return Err("a string cannot span lines".to_owned()),
            other => text.push(other),
        }
    }
    Err("a string is not closed".to_owned())
}

fn parse_array(raw: &str) -> Result<Vec<String>, String> {
    let Some(inner) = raw.strip_prefix('[').and_then(|text| text.strip_suffix(']')) else {
        return Err("an option list is not closed".to_owned());
    };
    let mut rest = inner.trim();
    if rest.is_empty() {
        return Err("a choice needs at least one option".to_owned());
    }
    let mut options = Vec::new();
    loop {
        let (text, used) = if let Some(tail) = rest.strip_prefix('"') {
            let (text, used) = quoted_prefix(tail)?;
            (text, used + 1)
        } else if let Some(comma) = rest.find(',') {
            (rest[..comma].trim_end().to_owned(), comma)
        } else {
            (rest.to_owned(), rest.len())
        };
        if text.is_empty() && !rest.starts_with('"') {
            return Err("a choice option cannot be empty".to_owned());
        }
        if !rest.starts_with('"') && text.contains(['"', '[', ']', '#']) {
            return Err(
                "an unquoted choice option cannot contain quotes, brackets or `#`".to_owned()
            );
        }
        options.push(text);
        rest = rest[used..].trim_start();
        if let Some(after) = rest.strip_prefix(',') {
            rest = after.trim_start();
            if rest.is_empty() {
                return Err("a choice list ends with a comma".to_owned());
            }
        } else if rest.is_empty() {
            break;
        } else {
            return Err("expected a comma between choice options".to_owned());
        }
    }
    Ok(options)
}

/// Read `"…"` from the start of `body` (without the opening quote); return text and bytes used.
fn quoted_prefix(body: &str) -> Result<(String, usize), String> {
    let mut text = String::new();
    let mut chars = body.char_indices();
    while let Some((index, ch)) = chars.next() {
        match ch {
            '"' => return Ok((text, index + 1)),
            '\\' => match chars.next().map(|(_, ch)| ch) {
                Some('"') => text.push('"'),
                Some('\\') => text.push('\\'),
                Some('n') => text.push('\n'),
                Some('t') => text.push('\t'),
                Some(other) => return Err(format!("unknown escape `\\{other}` in a choice")),
                None => return Err("a choice option is not closed".to_owned()),
            },
            '\n' | '\r' => return Err("a string cannot span lines".to_owned()),
            other => text.push(other),
        }
    }
    Err("a choice option is not closed".to_owned())
}

/// Written shortcuts, normalized to the `+` spelling the keymap already reads. Both
/// `ctrl+shift+s` and `ctrl-shift-s` are accepted; quoted text is never offered here.
pub(super) fn parse_chords(text: &str) -> Option<Vec<String>> {
    if text.trim().eq_ignore_ascii_case("none") {
        return Some(Vec::new());
    }
    let mut keys = Vec::new();
    for part in text.split(',') {
        let part = part.trim();
        if part.is_empty() {
            return None;
        }
        keys.push(normalize_chord(part)?);
    }
    Some(keys)
}

fn normalize_chord(part: &str) -> Option<String> {
    if crate::app::ui::keymap::Chord::parse(part).is_some() {
        return Some(part.to_ascii_lowercase());
    }
    let lower = part.to_ascii_lowercase();
    let mut pieces: Vec<&str> = lower.split('-').collect();
    let key = pieces.pop()?;
    if key.is_empty() || pieces.is_empty() {
        return None;
    }
    let mut ctrl = false;
    let mut alt = false;
    let mut shift = false;
    for piece in pieces {
        match piece {
            "ctrl" | "control" | "cmd" | "command" | "mod" => ctrl = true,
            "alt" | "option" => alt = true,
            "shift" => shift = true,
            _ => return None,
        }
    }
    let mut normalized = String::new();
    if ctrl {
        normalized.push_str("ctrl+");
    }
    if alt {
        normalized.push_str("alt+");
    }
    if shift {
        normalized.push_str("shift+");
    }
    normalized.push_str(key);
    crate::app::ui::keymap::Chord::parse(&normalized).map(|_| normalized)
}
