//! Tab and Shift+Tab on the page: indentation of the line the caret is on.

use crate::configure::Command;

/// Tab and Shift+Tab: two spaces deeper, or up to two spaces shallower, on the caret's line.
///
/// The edit moves the text and the caret follows it as a second command, because an edit leaves
/// the caret where the inserted text ends and the reader expects it where it was.
pub(super) fn indentation(shown: &str, caret: usize, more: bool) -> Vec<crate::configure::Command> {
    let caret = caret.min(shown.len());
    let start = shown[..caret].rfind('\n').map_or(0, |at| at + 1);
    if more {
        return vec![
            Command::Edit {
                span: start..start,
                text: "  ".to_owned(),
                run: crate::configure::EditRun::Alone,
            },
            Command::Caret { at: caret + 2, extend: false },
        ];
    }
    let end = caret.min(start + 2);
    let spaces = shown[start..end].chars().take_while(|c| *c == ' ').count();
    if spaces == 0 {
        return Vec::new();
    }
    vec![
        Command::Edit {
            span: start..start + spaces,
            text: String::new(),
            run: crate::configure::EditRun::Alone,
        },
        Command::Caret { at: caret - spaces, extend: false },
    ]
}

#[cfg(test)]
mod indentation_tests {
    use super::indentation;
    use crate::configure::Command;

    #[test]
    fn tab_makes_the_line_two_spaces_deeper() {
        let commands = indentation("one\n  two\n", 6, true);
        assert!(matches!(
            &commands[0],
            Command::Edit { span, text, .. } if *span == (4..4) && text.as_str() == "  "
        ));
        assert!(matches!(&commands[1], Command::Caret { at: 8, extend: false }));
    }

    #[test]
    fn shift_tab_takes_the_spaces_back_and_keeps_the_caret() {
        let commands = indentation("one\n  two\n", 8, false);
        assert!(matches!(
            &commands[0],
            Command::Edit { span, text, .. } if *span == (4..6) && text.is_empty()
        ));
        assert!(matches!(&commands[1], Command::Caret { at: 6, extend: false }));
    }

    #[test]
    fn a_line_with_no_indent_has_nothing_to_take() {
        assert!(indentation("one\n", 1, false).is_empty());
    }
}
