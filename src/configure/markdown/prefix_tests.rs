//! The marker in front of a block: where it ends, and what it turns into when it stops being one.

use super::{backspace, degrade, marker, surface};
use crate::configure::markdown::flow::Drawn;
use crate::configure::markdown::map::{Run, Style};

fn shown_of(prefix: &str, rest: &str) -> String {
    format!("{prefix}{rest}\n")
}

#[test]
fn a_bullet_keeps_its_line_and_loses_its_space() {
    let shown = shown_of("- ", "a");
    assert_eq!(marker(&shown, 2).as_ref().map(|it| &shown[it.clone()]), Some("- "));
    assert_eq!(surface("- ", "a"), "-");
}

#[test]
fn an_ordered_marker_glues_its_dot_to_the_text() {
    let shown = shown_of("1. ", "a");
    assert_eq!(marker(&shown, 3).as_ref().map(|it| &shown[it.clone()]), Some("1. "));
    assert_eq!(surface("1. ", "a"), "1.");
}

#[test]
fn a_quote_needs_the_escape_to_stop_being_one() {
    // `>a` is still a quote, so the marker is written as `\>`, which renders as `>`.
    assert_eq!(surface("> ", "a"), "\\>");
    let shown = shown_of("> ", "a");
    assert_eq!(marker(&shown, 3).as_ref().map(|it| &shown[it.clone()]), Some("> "));
}

#[test]
fn a_task_marker_needs_the_escape_too() {
    let shown = shown_of("- [ ] ", "a");
    assert_eq!(marker(&shown, 6).as_ref().map(|it| &shown[it.clone()]), Some("- [ ] "));
    assert_eq!(surface("- [ ] ", "a"), "\\- [ ]");
}

#[test]
fn a_heading_marker_is_read_at_its_own_width() {
    let shown = "# 标题\n";
    assert_eq!(marker(shown, 2).as_ref().map(|it| &shown[it.clone()]), Some("# "));
    let deeper = "### 标题\n";
    assert_eq!(marker(deeper, 4).as_ref().map(|it| &deeper[it.clone()]), Some("### "));
}

#[test]
fn prose_that_looks_like_a_marker_is_not_one() {
    for line in ["1.5 倍", "--arg", "*强调*", "a > b"] {
        let shown = format!("{line}\n");
        assert_eq!(marker(&shown, 1), None, "{line}");
    }
}

#[test]
fn backspace_at_the_content_start_degrades_a_list_only() {
    let shown = shown_of("- ", "a");
    let (span, text) = degrade(&shown, 2).expect("a downgrade");
    assert_eq!((&shown[span.clone()], text.as_str()), ("- ", "-"));
    assert_eq!(degrade(&shown, 3), None, "inside the text");

    let quoted = shown_of("> ", "a");
    assert_eq!(degrade(&quoted, 2), None, "a quote keeps its bar");

    let heading = "# a\n";
    assert_eq!(degrade(heading, 2), None, "a heading keeps its hashes");
}

/// One drawn run, enough for the backspace rules: they read the source range, the address and the
/// picture, and nothing about the pixels.
fn run(
    text: &str, source: std::ops::Range<usize>, url: Option<&str>,
    picture: Option<std::ops::Range<usize>>,
) -> Drawn {
    Drawn {
        run: Run {
            text: text.to_owned(),
            source,
            style: Style::Plain,
            url: url.map(str::to_owned),
            picture,
        },
        rect: egui::Rect::NOTHING,
        block: 0,
        galley: None,
        cell: None,
    }
}

#[test]
fn a_backspace_before_a_link_gives_the_bracket_back() {
    let source = "点这里：[例子](https://example.com) 结束。\n";
    let bracket = source.find('[').expect("an opening bracket");
    let open = bracket + 1;
    let link = run("例子", open..open + 6, Some("https://example.com"), None);
    let (span, text) = backspace(source, &[link], open).expect("a bracket escape");
    assert_eq!((span.clone(), text.as_str()), (bracket..bracket, "\\"));
    // The bracket stops being syntax, and the text that follows stays exactly as written.
    assert_eq!(
        format!("{}\\{}", &source[..span.start], &source[span.start..]),
        "点这里：\\[例子](https://example.com) 结束。\n"
    );
}

#[test]
fn a_backspace_before_a_picture_removes_the_whole_picture() {
    let source = "![说明](a.png)\n";
    let picture = 0..source.trim_end().len();
    let drawn = run("![说明](a.png)", 0..picture.end, None, Some(picture.clone()));
    let (span, text) = backspace(source, &[drawn], 0).expect("a picture goes whole");
    assert_eq!((span, text.as_str()), (picture, ""));
}

#[test]
fn a_backspace_inside_a_word_only_takes_a_character() {
    let source = "abc def\n";
    assert_eq!(backspace(source, &[run("abc", 0..3, None, None)], 2), None);
}
