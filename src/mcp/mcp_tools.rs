//! The MCP tool table: each tool is one control command, with a name and a schema.

/// One tool: what a host calls, and the control line it becomes.
pub(crate) struct Tool {
    pub(crate) name: &'static str,
    pub(crate) description: &'static str,
    /// Arguments in order, as `(name, json schema fragment)`.
    pub(crate) args: &'static [(&'static str, &'static str)],
    /// Build the control line from the arguments.
    pub(crate) line: fn(&[String]) -> String,
}

impl Tool {
    /// The command verb: a tool name is an identifier, a verb may be two words
    /// (`settings_set` → `settings set`).
    pub(crate) fn verb(&self) -> String {
        self.name.replace('_', " ")
    }
}

/// Arguments a caller may leave out. The command line already gives "not given" a meaning
/// (`read 10` is "from line ten on", `history` is the default count), so the schema must not
/// demand them; a missing one arrives as an empty string.
pub(crate) const OPTIONAL: &[&str] = &["to", "count", "key", "value"];

/// The command table as text: the same entries `tools/list` publishes.
///
/// One table feeds the MCP schema, the CLI help and the parser (see the test); two lists is how
/// a verb exists in one place and is rejected in the other.
pub(crate) fn help_text() -> String {
    let mut out = String::from("用法：just-open --cmd <命令> [参数...]\n\n");
    for tool in TOOLS {
        let args: Vec<String> =
            tool.args.iter().map(|(name, kind)| format!("<{name}:{kind}>").to_owned()).collect();
        out.push_str(&format!(
            "  {:<12} {:<32} {}\n",
            tool.verb(),
            args.join(" "),
            tool.description
        ));
    }
    out
}

/// The whole tool table. Each name maps onto a control command, never onto new behaviour.
pub(crate) const TOOLS: &[Tool] = &[
    Tool {
        name: "status",
        description: "状态栏内容：光标行列、行数、编码、换行符、大小",
        args: &[],
        line: |_| "status".to_owned(),
    },
    Tool {
        name: "tabs",
        description: "每个标签一行：序号、是否未保存、配置、路径",
        args: &[],
        line: |_| "tabs".to_owned(),
    },
    Tool {
        name: "open",
        description: "打开或切到一个文件",
        args: &[("path", "string")],
        line: |args| format!("open {}", args[0]),
    },
    Tool {
        name: "goto",
        description: "把光标移到第 N 行（1 基）",
        args: &[("line", "integer")],
        line: |args| format!("goto {}", args[0]),
    },
    Tool {
        name: "keys",
        description: "在窗口里按键，像读者亲手按一样；`4C` 是逐字输入，`C-a` `A-;` 是组合键",
        args: &[("keys", "string")],
        line: |args| format!("keys {}", args[0]),
    },
    Tool {
        name: "find",
        description: "在当前文件里查找，返回命中数量与行列",
        args: &[("query", "string")],
        line: |args| format!("find {}", args[0]),
    },
    Tool {
        name: "view",
        description: "窗口最近一帧画了什么：可见行的文字、被选中的列段、主光标和其他光标的位置",
        args: &[],
        line: |_| "view".to_owned(),
    },
    Tool {
        name: "matches",
        description: "再次查看上次查找的结果（长文件还在扫时用它接着问）",
        args: &[],
        line: |_| "matches".to_owned(),
    },
    Tool {
        name: "outline",
        description: "列出当前文件的声明与标题（只读；要开关大纲用 outline_on / outline_off）",
        args: &[],
        line: |_| "outline".to_owned(),
    },
    Tool {
        name: "outline_on",
        description: "打开左侧大纲栏",
        args: &[],
        line: |_| "outline on".to_owned(),
    },
    Tool {
        name: "outline_off",
        description: "收起左侧大纲栏",
        args: &[],
        line: |_| "outline off".to_owned(),
    },
    Tool {
        name: "history",
        description: "最近的消息，新的在前（level<TAB>text）",
        args: &[("count", "integer")],
        line: |args| {
            if args[0].is_empty() { "history".to_owned() } else { format!("history {}", args[0]) }
        },
    },
    Tool {
        name: "read",
        description: "读当前标签的文本：从第 from 行（1 基）到第 to 行，省略 to 读到末尾或 4000 行",
        args: &[("from", "integer"), ("to", "integer")],
        line: |args| {
            if args[1].is_empty() {
                format!("read {}", args[0])
            } else {
                format!("read {} {}", args[0], args[1])
            }
        },
    },
    Tool {
        name: "tab",
        description: "把第 index 个标签（0 基，与 tabs 的序号一致）切为当前标签",
        args: &[("index", "integer")],
        line: |args| format!("tab {}", args[0]),
    },
    Tool {
        name: "settings",
        description: "设置文件的全文（分节，可直接写回 settings.conf）",
        args: &[],
        line: |_| "settings".to_owned(),
    },
    Tool {
        name: "settings_get",
        description: "读一个设置值；值后面跟一个 TAB 与它来自哪里（设置文件还是某个预设）",
        args: &[("key", "string")],
        line: |args| format!("settings get {}", args[0]),
    },
    Tool {
        name: "settings_set",
        description: "改一个设置值，空值删除后缀项（如 wrap=true、theme=dark、config_for.txt=Markdown）",
        args: &[("key", "string"), ("value", "string")],
        line: |args| format!("settings set {} {}", args[0], args[1]),
    },
    Tool {
        name: "profiles",
        description: "列出可挂载的预设：名称、是否已挂载、随程序提供还是自己写的、键数、说明",
        args: &[],
        line: |_| "profiles".to_owned(),
    },
    Tool {
        name: "syntaxes",
        description: "列出可用的语法包文件：语法名、随程序提供还是自己放的、路径；解析失败的名字是 —",
        args: &[],
        line: |_| "syntaxes".to_owned(),
    },
    Tool {
        name: "attach",
        description: "挂载一个预设（追加到最后，因此可覆盖先前挂载的值），立即生效",
        args: &[("name", "string")],
        line: |args| format!("attach {}", args[0]),
    },
    Tool {
        name: "detach",
        description: "卸载一个预设，文件保留",
        args: &[("name", "string")],
        line: |args| format!("detach {}", args[0]),
    },
    Tool {
        name: "remove",
        description: "删除一个自己写的预设并卸载它（随程序提供的只能卸载）",
        args: &[("name", "string")],
        line: |args| format!("remove {}", args[0]),
    },
    Tool {
        name: "packs",
        description: "列出已导入的包：名称、说明、各自带几个预设与几个语法",
        args: &[],
        line: |_| "packs".to_owned(),
    },
    Tool {
        name: "pack_import",
        description: "导入一个 .justopen-pack：它的预设与语法落到读者的目录里，包本身留下作记录",
        args: &[("path", "string")],
        line: |args| format!("pack import {}", args[0]),
    },
    Tool {
        name: "pack_export",
        description: "把一个导入过的包写回文件，交给别人",
        args: &[("name", "string"), ("path", "string")],
        line: |args| format!("pack export {} {}", args[0], args[1]),
    },
    Tool {
        name: "pack_remove",
        description: "删除一个导入的包，连同它放下的那些文件",
        args: &[("name", "string")],
        line: |args| format!("pack remove {}", args[0]),
    },
    Tool {
        name: "select",
        description: "选中一段字节范围",
        args: &[("start", "integer"), ("end", "integer")],
        line: |args| format!("select {} {}", args[0], args[1]),
    },
    Tool {
        name: "insert",
        description: "在第 row 行第 column 列插入文本（1 基行，0 基字符列）",
        args: &[("row", "integer"), ("column", "integer"), ("text", "string")],
        line: |args| format!("insert {} {} {}", args[0], args[1], args[2]),
    },
    Tool {
        name: "replace",
        description: "把字面量 query 全部替换为 text",
        args: &[("query", "string"), ("text", "string")],
        line: |args| format!("replace {} {}", args[0], args[1]),
    },
    Tool {
        name: "config",
        description: "把当前标签切到某个配置（默认 / 只读 / Markdown …）",
        args: &[("name", "string")],
        line: |args| format!("config {}", args[0]),
    },
    Tool {
        name: "syntax",
        description: "指定当前后缀用什么语言高亮；空字符串恢复自动",
        args: &[("language", "string")],
        line: |args| format!("syntax {}", args[0]),
    },
    Tool {
        name: "save",
        description: "保存当前标签（外部改动未确认时会被拒绝一次）",
        args: &[],
        line: |_| "save".to_owned(),
    },
    Tool {
        name: "close", description: "关闭当前标签", args: &[], line: |_| "close".to_owned()
    },
    Tool {
        name: "undo",
        description: "撤销一步（走文档模型，不是控件）",
        args: &[],
        line: |_| "undo".to_owned(),
    },
    Tool { name: "redo", description: "重做一步", args: &[], line: |_| "redo".to_owned() },
    Tool {
        name: "typography",
        description: "报告当前配置的字号与折行；给出 key（size / wrap）与 value 时改为设置",
        args: &[("key", "string"), ("value", "integer")],
        line: |args| {
            // Empty key asks without changing anything; a key alone asks that one setting, which
            // is the `typography size` form the command line accepts.
            match (args[0].is_empty(), args[1].is_empty()) {
                (true, _) => "typography".to_owned(),
                (false, true) => format!("typography {}", args[0]),
                (false, false) => format!("typography {} {}", args[0], args[1]),
            }
        },
    },
    Tool {
        name: "fold",
        description: "折叠第 N 行（1 基）开头的块；已折叠则展开",
        args: &[("line", "integer")],
        line: |args| format!("fold {}", args[0]),
    },
    Tool {
        name: "unfold",
        description: "展开当前标签的所有折叠块",
        args: &[],
        line: |_| "unfold".to_owned(),
    },
    Tool { name: "quit", description: "退出 just-open", args: &[], line: |_| "quit".to_owned() },
];
