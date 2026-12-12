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
    let mut out = String::from("usage: just-open --cmd <verb> [arguments...]\n\n");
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
        description: "The status bar: caret line and column, line count, encoding, line endings, size",
        args: &[],
        line: |_| "status".to_owned(),
    },
    Tool {
        name: "tabs",
        description: "One line per tab: index, unsaved mark, configuration, path",
        args: &[],
        line: |_| "tabs".to_owned(),
    },
    Tool {
        name: "open",
        description: "Open a file, or switch to it if it is already open",
        args: &[("path", "string")],
        line: |args| format!("open {}", args[0]),
    },
    Tool {
        name: "goto",
        description: "Move the caret to line N (1-based)",
        args: &[("line", "integer")],
        line: |args| format!("goto {}", args[0]),
    },
    Tool {
        name: "keys",
        description: "Press keys in the window as the reader would; `4C` types the text, `C-a` and `A-;` are chords",
        args: &[("keys", "string")],
        line: |args| format!("keys {}", args[0]),
    },
    Tool {
        name: "find",
        description: "Search the current file; returns the hit count and their lines and columns",
        args: &[("query", "string")],
        line: |args| format!("find {}", args[0]),
    },
    Tool {
        name: "view",
        description: "What the last frame drew: the text of the visible lines, the selected column spans, the main caret and the other carets",
        args: &[],
        line: |_| "view".to_owned(),
    },
    Tool {
        name: "matches",
        description: "Look at the last search again (ask again while a long file is still being scanned)",
        args: &[],
        line: |_| "matches".to_owned(),
    },
    Tool {
        name: "outline",
        description: "List the current file's declarations and headings (read-only; use outline_on / outline_off to show or hide the panel)",
        args: &[],
        line: |_| "outline".to_owned(),
    },
    Tool {
        name: "outline_on",
        description: "Show the outline panel",
        args: &[],
        line: |_| "outline on".to_owned(),
    },
    Tool {
        name: "outline_off",
        description: "Hide the outline panel",
        args: &[],
        line: |_| "outline off".to_owned(),
    },
    Tool {
        name: "history",
        description: "Recent messages, newest first (level<TAB>text)",
        args: &[("count", "integer")],
        line: |args| {
            if args[0].is_empty() { "history".to_owned() } else { format!("history {}", args[0]) }
        },
    },
    Tool {
        name: "read",
        description: "Read the current tab's text from line `from` (1-based) to line `to`; leave `to` empty to read to the end or 4000 lines",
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
        description: "Make tab `index` (0-based, as `tabs` numbers them) the current tab",
        args: &[("index", "integer")],
        line: |args| format!("tab {}", args[0]),
    },
    Tool {
        name: "settings",
        description: "The whole settings file, sectioned, ready to be written back as settings.conf",
        args: &[],
        line: |_| "settings".to_owned(),
    },
    Tool {
        name: "settings_get",
        description: "Read one setting: the value, a TAB, and where it comes from (the settings file or a preset)",
        args: &[("key", "string")],
        line: |args| format!("settings get {}", args[0]),
    },
    Tool {
        name: "settings_set",
        description: "Change one setting; an empty value removes a per-suffix entry (for example wrap=true, theme=dark, config_for.txt=Markdown)",
        args: &[("key", "string"), ("value", "string")],
        line: |args| format!("settings set {} {}", args[0], args[1]),
    },
    Tool {
        name: "profiles",
        description: "List mountable presets: name, whether it is mounted, shipped or written here, key count, description",
        args: &[],
        line: |_| "profiles".to_owned(),
    },
    Tool {
        name: "syntaxes",
        description: "List the syntax packs available: syntax name, shipped or added here, path; a name that will not parse is —",
        args: &[],
        line: |_| "syntaxes".to_owned(),
    },
    Tool {
        name: "attach",
        description: "Mount a preset (appended last, so its values win), effective at once",
        args: &[("name", "string")],
        line: |args| format!("attach {}", args[0]),
    },
    Tool {
        name: "detach",
        description: "Unmount a preset; the file stays",
        args: &[("name", "string")],
        line: |args| format!("detach {}", args[0]),
    },
    Tool {
        name: "remove",
        description: "Delete a preset written here and unmount it (shipped ones can only be unmounted)",
        args: &[("name", "string")],
        line: |args| format!("remove {}", args[0]),
    },
    Tool {
        name: "packs",
        description: "List imported packs: name, description, how many presets and syntaxes each brings",
        args: &[],
        line: |_| "packs".to_owned(),
    },
    Tool {
        name: "pack_import",
        description: "Import a .justopen-pack: its presets and syntaxes land in the reader's own directory, the pack stays as a record",
        args: &[("path", "string")],
        line: |args| format!("pack import {}", args[0]),
    },
    Tool {
        name: "pack_export",
        description: "Write an imported pack back to a file, to hand to someone else",
        args: &[("name", "string"), ("path", "string")],
        line: |args| format!("pack export {} {}", args[0], args[1]),
    },
    Tool {
        name: "pack_remove",
        description: "Delete an imported pack and the files it dropped",
        args: &[("name", "string")],
        line: |args| format!("pack remove {}", args[0]),
    },
    Tool {
        name: "select",
        description: "Select a range of bytes",
        args: &[("start", "integer"), ("end", "integer")],
        line: |args| format!("select {} {}", args[0], args[1]),
    },
    Tool {
        name: "insert",
        description: "Insert text at line `row`, character column `column` (line 1-based, column 0-based)",
        args: &[("row", "integer"), ("column", "integer"), ("text", "string")],
        line: |args| format!("insert {} {} {}", args[0], args[1], args[2]),
    },
    Tool {
        name: "replace",
        description: "Replace every literal occurrence of `query` with `text`",
        args: &[("query", "string"), ("text", "string")],
        line: |args| format!("replace {} {}", args[0], args[1]),
    },
    Tool {
        name: "config",
        description: "Switch the current tab to a configuration (Default / read-only / Markdown …)",
        args: &[("name", "string")],
        line: |args| format!("config {}", args[0]),
    },
    Tool {
        name: "syntax",
        description: "Choose the syntax that highlights the current suffix; an empty string goes back to automatic",
        args: &[("language", "string")],
        line: |args| format!("syntax {}", args[0]),
    },
    Tool {
        name: "save",
        description: "Save the current tab (refused once while an outside change is unconfirmed)",
        args: &[],
        line: |_| "save".to_owned(),
    },
    Tool {
        name: "close",
        description: "Close the current tab",
        args: &[],
        line: |_| "close".to_owned(),
    },
    Tool {
        name: "undo",
        description: "Undo one step (through the document model, not a widget)",
        args: &[],
        line: |_| "undo".to_owned(),
    },
    Tool { name: "redo", description: "Redo one step", args: &[], line: |_| "redo".to_owned() },
    Tool {
        name: "typography",
        description: "Report the current configuration's size and wrapping; give `key` (size / wrap) and `value` to set instead",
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
        description: "Fold the block starting at line N (1-based), or unfold it if it is folded",
        args: &[("line", "integer")],
        line: |args| format!("fold {}", args[0]),
    },
    Tool {
        name: "unfold",
        description: "Unfold every folded block in the current tab",
        args: &[],
        line: |_| "unfold".to_owned(),
    },
    Tool {
        name: "theme",
        description: "Report the colours in force as name and #rrggbb; give `key` for one colour (pack spellings and the aliases bg / panel / fg all work)",
        args: &[("key", "string")],
        line: |args| {
            if args[0].is_empty() { "theme".to_owned() } else { format!("theme {}", args[0]) }
        },
    },
    Tool {
        name: "icons",
        description: "List the icon set by name",
        args: &[],
        line: |_| "icons".to_owned(),
    },
    Tool { name: "quit", description: "Quit just-open", args: &[], line: |_| "quit".to_owned() },
];
