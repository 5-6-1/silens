//! Indentation as a pure function, so it can be tested without a document.

/// One line with a level added or removed; `None` when the line is already at the limit.
///
/// Four spaces for a tab, and Shift+Tab removes whichever the line actually uses. A line whose
/// text would not change is reported as `None` so the caller does not write a no-op edit.
pub(crate) fn indented(line: &str, direction: i32) -> Option<String> {
    let changed = if direction > 0 {
        format!("    {line}")
    } else {
        line.strip_prefix("    ").or_else(|| line.strip_prefix('\t'))?.to_owned()
    };
    Some(changed)
}

#[cfg(test)]
#[path = "indent_tests.rs"]
mod indent_tests;
