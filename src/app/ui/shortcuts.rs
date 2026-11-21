//! The key sheet the help window prints.
//!
//! One table, so the sheet cannot quietly drift from the keyboard: every line below is a chord
//! the key layer actually answers (`actions::handle_keys`, the tab keys, the find card). A
//! shortcut that gets removed from the code has to be removed from here too, or the sheet would
//! promise a key that does nothing — which is worse than not listing it.

/// One line of the sheet: the chord as it is written on a key cap, and what it does.
pub(crate) struct Line {
    pub(crate) keys: &'static str,
    pub(crate) what: &'static str,
}

/// A titled run of lines.
pub(crate) struct Section {
    pub(crate) title: &'static str,
    pub(crate) lines: &'static [Line],
}

const FILE: Section = Section {
    title: "文件",
    lines: &[
        Line { keys: "Ctrl+O", what: "打开文件" },
        Line { keys: "Ctrl+P", what: "按名字打开" },
        Line { keys: "Ctrl+N", what: "新建未命名" },
        Line { keys: "Ctrl+S", what: "保存" },
        Line { keys: "Ctrl+W", what: "关闭标签" },
        Line { keys: "Ctrl+Tab", what: "下一个标签" },
        Line { keys: "Ctrl+R", what: "重命名当前标签" },
    ],
};

const EDIT: Section = Section {
    title: "编辑",
    lines: &[
        Line { keys: "Ctrl+Z", what: "撤销" },
        Line { keys: "Ctrl+Y / Ctrl+Shift+Z", what: "重做" },
        Line { keys: "Ctrl+A", what: "全选" },
        Line { keys: "Tab / Shift+Tab", what: "缩进 / 反缩进" },
        Line { keys: "Ctrl+F", what: "查找" },
        Line { keys: "Ctrl+H", what: "查找并替换" },
        Line { keys: "Ctrl+G / F4", what: "跳到行" },
    ],
};

const VIEW: Section = Section {
    title: "视图",
    lines: &[
        Line { keys: "Ctrl+E", what: "渲染 / 编辑" },
        Line { keys: "Ctrl+B", what: "侧边栏" },
        Line { keys: "Ctrl+= / Ctrl+-", what: "放大 / 缩小" },
        Line { keys: "Ctrl+0", what: "恢复原大" },
        Line { keys: "F1", what: "本窗口" },
    ],
};

/// Normal mode of the vim-like key map: the keys the translator adds on top of the three
/// sections above. Ctrl+S, Ctrl+F and the rest still work there, but they are already listed.
const HELIX: Section = Section {
    title: "模式键（键位 = Helix）",
    lines: &[
        // Helix is selection first: a normal-mode cursor is one character, every motion extends
        // that selection, and d/c/y act on it. There is no `d` waiting for a motion.
        Line { keys: "h j k l", what: "左 下 上 右（每次扩一格选区）" },
        Line { keys: "w / b / e", what: "选到下一个词首 / 上一个词首 / 词尾" },
        Line { keys: "gh / gl / gs", what: "行首 / 行尾 / 第一个非空白字符" },
        Line { keys: "gg / G / 12G", what: "文件首 / 文件尾 / 第 12 行" },
        Line { keys: "f c / t c；;  ,", what: "行内找字符；重复 / 反向重复" },
        Line { keys: "x", what: "选中整行（再按 d 删行）" },
        Line { keys: "d / c / y", what: "删除 / 修改 / 复制当前选区" },
        Line { keys: "v", what: "选择模式：动作只扩展不重开" },
        Line { keys: "p / P", what: "粘贴到选区后 / 前" },
        Line { keys: "i / a / I / A", what: "在选区前 / 后 / 行首 / 行尾插入" },
        Line { keys: "o / O", what: "在下方 / 上方开新行插入" },
        Line { keys: "u / U", what: "撤销 / 重做" },
        Line { keys: "%", what: "全选" },
        Line { keys: "Esc", what: "回到普通模式（一个字符的选区）" },
        Line { keys: "3l / 12G", what: "数字是次数或行号" },
    ],
};

/// The sheet, with the mode section only when that mode is the one in use.
pub(crate) fn sections(helix: bool) -> Vec<&'static Section> {
    let mut sections = vec![&FILE, &EDIT, &VIEW];
    if helix {
        sections.push(&HELIX);
    }
    sections
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sheet names chords; a chord has to be readable by the binding parser, or a reader
    /// would copy it into `settings.conf` and get nothing.
    #[test]
    fn every_chord_reads_as_a_binding() {
        for section in sections(true) {
            for line in section.lines {
                // A line may offer two chords separated by " / "; the second may be empty.
                for chord in line.keys.split(" / ") {
                    let chord = chord.trim();
                    // Descriptions of sequences (gg, dd) and modifier-less keys are not bindings
                    // on their own; only the ones with a `+` are checked.
                    if chord.contains('+') && !chord.contains(' ') {
                        assert!(
                            crate::app::keymap::Chord::parse(chord).is_some(),
                            "{}: {chord} does not read as a binding",
                            section.title
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_mode_section_appears_only_in_that_mode() {
        assert!(!sections(false).iter().any(|s| s.title.contains("Helix")));
        assert!(sections(true).iter().any(|s| s.title.contains("Helix")));
    }
}
