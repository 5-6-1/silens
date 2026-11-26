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

/// Split the source into the text to draw and the outline.
///
/// A heading that already carries `{#id}` keeps it; one that does not gets a generated id. The
/// injection is what lets the outline scroll: the library only remembers headings with an explicit
/// anchor, and rewriting the heading attributes is the supported way to give it one.
pub(crate) fn with_outline(markdown: &str) -> (String, Vec<Heading>) {
    let mut out = String::with_capacity(markdown.len() + 64);
    let mut headings: Vec<Heading> = Vec::new();
    let mut in_fence = false;
    for line in markdown.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            out.push_str(line);
            out.push('\n');
            continue;
        }
        // A `#` inside a fence is a comment in someone's language, not a heading.
        let level = if in_fence {
            0
        } else {
            trimmed.chars().take_while(|character| *character == '#').count()
        };
        if level == 0 || level > 6 || !trimmed[level..].starts_with(' ') {
            out.push_str(line);
            out.push('\n');
            continue;
        }
        let text = trimmed[level..].trim();
        if text.is_empty() {
            out.push_str(line);
            out.push('\n');
            continue;
        }
        match text.split_once("{#") {
            // Already anchored: keep the line exactly as written.
            Some((text, rest)) => {
                let id = rest.split('}').next().unwrap_or("").trim().to_owned();
                out.push_str(line);
                out.push('\n');
                headings.push(Heading { level, text: text.trim_end().to_owned(), id });
            }
            // No anchor: append one, and remember it.
            None => {
                let id =
                    format!("h{}-{}", headings.len(), text.chars().take(16).collect::<String>())
                        .replace([' ', '\t', '{', '}', '(', ')', '[', ']'], "-");
                out.push_str(trimmed);
                out.push_str(&format!(" {{#{id}}}\n"));
                headings.push(Heading { level, text: text.to_owned(), id });
            }
        }
    }
    (out, headings)
}

/// Turn relative image and link targets into `file://` URIs under `directory`.
///
/// Only targets that are plainly relative are touched: an `https:`, `mailto:`, `data:` or
/// `#anchor` target is left exactly as written.
pub(crate) fn resolve_relative_targets(markdown: &str, directory: &std::path::Path) -> String {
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
    out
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

/// Install the fence theme the editor itself uses, once per light/dark switch.
///
/// The viewer borrows the cache, so this has to happen before it is built; the theme name is the
/// one the viewer is then told to read.
pub(crate) fn fence_theme(
    cache: &mut egui_commonmark::CommonMarkCache, installed: &mut Option<bool>,
) {
    let dark = crate::theme::is_dark();
    if *installed == Some(dark) {
        return;
    }
    let themes = two_face::theme::extra();
    let name = if dark {
        two_face::theme::EmbeddedThemeName::MonokaiExtended
    } else {
        two_face::theme::EmbeddedThemeName::MonokaiExtendedLight
    };
    cache.add_syntax_theme("just-open", themes.get(name).clone());
    *installed = Some(dark);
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
    fn an_outline_gets_an_id_for_every_heading() {
        let (text, outline) = with_outline("# One\n\nbody\n\n## Two\n\n### Three\n");
        assert_eq!(outline.len(), 3);
        assert_eq!(outline[0].level, 1);
        assert_eq!(outline[1].text, "Two");
        for heading in &outline {
            assert!(
                text.contains(&format!("{{#{}}}", heading.id)),
                "{} missing its id",
                heading.text
            );
        }
    }

    #[test]
    fn an_existing_anchor_is_kept_and_not_duplicated() {
        let (text, outline) = with_outline("## 二级标题 {#second}\n");
        assert_eq!(outline[0].id, "second");
        assert_eq!(text.matches("{#").count(), 1, "{text}");
    }

    #[test]
    fn a_hash_inside_code_is_not_a_heading() {
        let (_, outline) = with_outline("#include <stdio.h>\n```\n# not a heading\n```\n");
        assert!(outline.is_empty(), "{:?}", outline.iter().map(|h| &h.text).collect::<Vec<_>>());
    }
}
