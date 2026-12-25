//! Rewriting a Markdown source before it is drawn.
//!
//! Two jobs live here, both pure string work and both testable without a window: giving every
//! heading an anchor id (the viewer only scrolls to headings that have one), and turning
//! relative image and link targets into `file://` URIs under the document's own folder.

/// One heading of the outline.
#[derive(Debug)]
pub(crate) struct Heading {
    pub(crate) level: usize,
    pub(crate) text: String,
    pub(crate) id: String,
}

/// The outline: every heading's level, name and anchor, in the order the document lists them.
///
/// A heading that already carries `{#id}` keeps it; one that does not is given an anchor of its own,
/// because that anchor is what the outline scrolls by.
pub(crate) fn outline(markdown: &str) -> Vec<Heading> {
    walk(markdown, None)
}

/// Walk the source once: the outline, and — when `out` is given — the text with anchors injected.
fn walk(markdown: &str, mut out: Option<&mut String>) -> Vec<Heading> {
    fn emit(out: &mut Option<&mut String>, text: &str) {
        if let Some(out) = out.as_deref_mut() {
            out.push_str(text);
        }
    }
    fn emit_line(out: &mut Option<&mut String>, line: &str) {
        emit(out, line);
        emit(out, "\n");
    }
    let mut headings: Vec<Heading> = Vec::new();
    let mut in_fence = false;
    for line in markdown.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            emit_line(&mut out, line);
            continue;
        }
        // A `#` inside a fence is a comment in someone's language, not a heading.
        let level = if in_fence {
            0
        } else {
            trimmed.chars().take_while(|character| *character == '#').count()
        };
        if level == 0 || level > 6 || !trimmed[level..].starts_with(' ') {
            emit_line(&mut out, line);
            continue;
        }
        let text = trimmed[level..].trim();
        if text.is_empty() {
            emit_line(&mut out, line);
            continue;
        }
        match text.split_once("{#") {
            // Already anchored: keep the line exactly as written.
            Some((text, rest)) => {
                let id = rest.split('}').next().unwrap_or("").trim().to_owned();
                emit_line(&mut out, line);
                headings.push(Heading { level, text: text.trim_end().to_owned(), id });
            }
            // No anchor: append one, and remember it.
            None => {
                let id =
                    format!("h{}-{}", headings.len(), text.chars().take(16).collect::<String>())
                        .replace([' ', '\t', '{', '}', '(', ')', '[', ']'], "-");
                emit(&mut out, trimmed);
                emit(&mut out, &format!(" {{#{id}}}\n"));
                headings.push(Heading { level, text: text.to_owned(), id });
            }
        }
    }
    headings
}

/// Turn relative image and link targets into `file://` URIs under `directory`.
///
/// Only targets that are plainly relative are touched: an `https:`, `mailto:`, `data:` or
/// `#anchor` target is left exactly as written.
///
/// Borrowed when nothing needs rewriting, which is the usual case for a document whose images are
/// already absolute or that has no images at all: the page is laid out every frame, and a copy of
/// the whole file per frame only to return it unchanged is the cost this avoids.
pub(crate) fn resolve_relative_targets<'a>(
    markdown: &'a str, directory: &std::path::Path,
) -> std::borrow::Cow<'a, str> {
    if !any_target_needs_a_path(markdown, directory) {
        return std::borrow::Cow::Borrowed(markdown);
    }
    let mut out = String::with_capacity(markdown.len() + 64);
    let mut rest = markdown;
    while let Some(at) = rest.find("](") {
        out.push_str(&rest[..=at + 1]);
        rest = &rest[at + 2..];
        let Some(end) = rest.find(')') else {
            break;
        };
        let target = &rest[..end];
        out.push_str(&uri_for(target, directory));
        out.push(')');
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    std::borrow::Cow::Owned(out)
}

/// Whether any `](target)` in `markdown` would be rewritten by [`resolve_relative_targets`].
fn any_target_needs_a_path(markdown: &str, directory: &std::path::Path) -> bool {
    let mut rest = markdown;
    while let Some(at) = rest.find("](") {
        rest = &rest[at + 2..];
        let Some(end) = rest.find(')') else {
            return false;
        };
        let target = &rest[..end];
        if uri_for(target, directory) != target {
            return true;
        }
        rest = &rest[end + 1..];
    }
    false
}
fn uri_for(target: &str, directory: &std::path::Path) -> String {
    let trimmed = target.trim();
    // An anchor, an empty target, anything with a URI scheme (`https:`, `mailto:`, `data:`,
    // `file:`) or an already absolute path needs no help.
    if trimmed.is_empty() || trimmed.starts_with('#') || has_uri_scheme(trimmed) {
        return target.to_owned();
    }
    let path = std::path::Path::new(trimmed);
    let path = if path.is_absolute() { path.to_path_buf() } else { directory.join(path) };
    format!("file:///{}", path.display().to_string().replace('\\', "/"))
}

/// Whether the target starts with a URI scheme, by the grammar rather than by `://`.
///
/// A single letter followed by a colon is a Windows drive (`D:\a.png`), not a scheme.
fn has_uri_scheme(target: &str) -> bool {
    let Some((scheme, _)) = target.split_once(':') else {
        return false;
    };
    scheme.len() > 1
        && scheme.starts_with(|character: char| character.is_ascii_alphabetic())
        && scheme.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '+' | '-' | '.')
        })
}

/// The last heading at or above the viewport top; an unknown position is `f32::MAX` and cannot be
/// current. Before the first heading the document's own title answers, hence index 0.
pub(crate) fn chapter_index(heading_ys: &[f32], scroll: f32) -> Option<usize> {
    if heading_ys.is_empty() {
        return None;
    }
    let mut index = 0;
    for (position, y) in heading_ys.iter().enumerate() {
        if *y <= scroll {
            index = position;
        }
    }
    Some(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at() -> std::path::PathBuf {
        std::path::PathBuf::from(r"D:\docs")
    }

    #[test]
    fn a_relative_image_becomes_a_file_uri() {
        let out = resolve_relative_targets("![alt](images/a.png)", &at());
        assert_eq!(out, "![alt](file:///D:/docs/images/a.png)");
    }

    /// A page is laid out every frame; a document with nothing to rewrite must not be copied.
    #[test]
    fn a_document_with_nothing_to_rewrite_is_borrowed() {
        let source = "# Title\n\n![a](https://example.com/a.png) and [b](#anchor)";
        assert!(matches!(
            resolve_relative_targets(source, &at()),
            std::borrow::Cow::Borrowed(text) if text == source
        ));
        let image = "![a](images/a.png)";
        assert!(matches!(resolve_relative_targets(image, &at()), std::borrow::Cow::Owned(_)));
    }

    #[test]
    fn an_absolute_target_is_left_alone() {
        let source = "![a](https://example.com/a.png) [b](mailto:x@y) [c](#top)";
        assert_eq!(resolve_relative_targets(source, &at()), source);
    }

    #[test]
    fn every_link_is_resolved_not_just_the_first() {
        let out = resolve_relative_targets("[a](one.md) and [b](two.md)", &at());
        assert!(out.contains("file:///D:/docs/one.md"), "{out}");
        assert!(out.contains("file:///D:/docs/two.md"), "{out}");
    }

    #[test]
    fn text_outside_a_link_is_untouched() {
        let source = "plain (parentheses) and [text](x.png) tail";
        let out = resolve_relative_targets(source, &at());
        assert!(out.starts_with("plain (parentheses) and "));
        assert!(out.ends_with(" tail"));
    }

    #[test]
    fn a_windows_drive_path_is_absolute_not_a_scheme() {
        let out = resolve_relative_targets("![a](D:/pics/a.png)", &at());
        assert_eq!(out, "![a](file:///D:/pics/a.png)");
    }

    #[test]
    fn an_outline_names_every_heading_with_an_anchor_of_its_own() {
        let outline = outline("# One\n\nbody\n\n## Two\n\n### Three\n");
        assert_eq!(outline.len(), 3);
        assert_eq!(outline[0].level, 1);
        assert_eq!(outline[1].text, "Two");
        let ids: std::collections::HashSet<&str> =
            outline.iter().map(|heading| heading.id.as_str()).collect();
        assert_eq!(ids.len(), 3, "one anchor each: {ids:?}");
    }

    #[test]
    fn an_existing_anchor_is_kept() {
        let outline = outline("## 二级标题 {#second}\n");
        assert_eq!(outline[0].id, "second");
        assert_eq!(outline[0].text, "二级标题", "the anchor is not part of the name");
    }

    #[test]
    fn a_hash_inside_code_is_not_a_heading() {
        let outline = outline("#include <stdio.h>\n```\n# not a heading\n```\n");
        assert!(outline.is_empty(), "{:?}", outline.iter().map(|h| &h.text).collect::<Vec<_>>());
    }
}
