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
        name: "find",
        description: "在当前文件里查找，返回命中数量与行列",
        args: &[("query", "string")],
        line: |args| format!("find {}", args[0]),
    },
    Tool {
        name: "outline",
        description: "列出当前文件的声明与标题",
        args: &[],
        line: |_| "outline".to_owned(),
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
];
