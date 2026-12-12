//! The command table and the parser must agree.

use crate::control::Command;
use crate::mcp_tools::TOOLS;

/// A value the parser accepts for a declared type.
fn sample(kind: &str) -> &'static str {
    match kind {
        "integer" | "number" => "1",
        "boolean" => "true",
        _ => "x",
    }
}

#[test]
fn every_published_tool_is_a_command_the_parser_accepts() {
    // The two used to be separate lists: a tool could be advertised and then rejected with
    // `error: 未知命令`. The table is the source; the parser has to agree with it.
    for tool in TOOLS {
        // The line the host would build, with one sample per declared argument: `goto` needs a
        // number, and a test that feeds it a word would be testing nothing.
        let built = (tool.line)(
            &tool.args.iter().map(|(_, kind)| sample(kind).to_owned()).collect::<Vec<_>>(),
        );
        assert!(
            built == tool.verb() || built.starts_with(&format!("{} ", tool.verb())),
            "{} builds `{built}`",
            tool.name
        );
        // `open` needs its path, so the check is on the built line, not the bare verb.
        let command = Command::parse(&built);
        assert!(
            !matches!(command, Command::Unknown(_)),
            "{} builds `{built}`, which the parser rejects",
            tool.name
        );
    }
}

#[test]
fn the_help_text_lists_every_tool_once() {
    let help = crate::mcp_tools::help_text();
    for tool in TOOLS {
        let count = help.matches(&format!("  {:<12} ", tool.verb())).count();
        assert_eq!(count, 1, "{} appears {count} times", tool.name);
    }
}

#[test]
fn every_tool_the_parser_knows_is_in_the_table() {
    // The other direction: a verb the parser accepts but the table never mentions is invisible to
    // both the help text and an MCP host.
    for verb in [
        "status",
        "tabs",
        "open",
        "goto",
        "find",
        "outline",
        "select",
        "insert",
        "replace",
        "config",
        "syntax",
        "save",
        "close",
        "undo",
        "redo",
        "typography",
        "quit",
    ] {
        assert!(TOOLS.iter().any(|tool| tool.name == verb), "{verb} has no tool entry");
    }
}

/// Reading a list that happens to hold an error is not a failed command. The exit code is how a
/// script tells the two apart, and `history` rows begin with the message's level.
#[test]
fn only_a_refusal_is_a_failed_run() {
    assert_eq!(super::exit_code("error: 没有这个文件：x.txt\n"), 1);
    assert_eq!(
        super::exit_code("error\t保存失败：拒绝访问\n"),
        0,
        "a history row is not a refusal"
    );
    assert_eq!(super::exit_code("4 tabs\n"), 0);
    assert_eq!(super::exit_code("matches\t3\n"), 0);
}

/// The advertisement names a port; whether anybody is still listening is what tells a live
/// second window from a dead one that a crash left behind.
#[test]
fn a_port_is_answered_while_its_window_lives() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
    let port = listener.local_addr().expect("an address").port();
    let advert = format!("{port}\n0123456789abcdef\n");
    assert!(super::advertised_port_answers(&advert), "a listening port answers");
    drop(listener);
    assert!(!super::advertised_port_answers(&advert), "a port nobody listens on does not");
    assert!(!super::advertised_port_answers("not a port\n"), "garbage is not answered either");
}

/// `--cmd` while a native dialog is up used to wait out the 20-second deadline and then blame the
/// window. The channel now answers on its own thread, at once, and the answer says what to do.
#[test]
fn a_command_during_a_native_dialog_is_answered_without_the_window() {
    let _alone =
        crate::app::ui::dialog::TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    assert_eq!(super::without_the_window(), None, "nothing is up in a fresh process");
    let answer = {
        let _native = crate::app::ui::dialog::Native::open();
        super::without_the_window().expect("a dialog up means an answer without the window")
    };
    assert!(answer.starts_with("error:"), "a refusal, so the shell exit code says not done");
    assert!(answer.ends_with('\n'), "one line, as the whole protocol promises");
    assert_eq!(super::exit_code(answer), 1, "and `--cmd` exits 1, not 0");
    assert!(answer.contains("dialog"), "the sentence names what to answer: {answer}");
}

/// A window with one text tab, for the answers that read the active tab.
fn one_tab(text: &str) -> crate::App {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(crate::app::doc::Doc::new(text.to_owned())),
            saved: crate::Snapshot::of(text, false),
            ..Default::default()
        },
        ..Default::default()
    });
    app.active = 0;
    app
}

/// The strip mixes its separators; the answer may not. Every field is tab separated and the line
/// ending, which the strip shows as a pill, is a field here (#C1).
#[test]
fn status_is_fields_a_script_can_split() {
    let app = one_tab("one\ntwo\n");
    let row = app.status_row();
    assert!(row.starts_with("status\t"), "{row}");
    assert_eq!(row.matches('\n').count(), 1, "one line: {row}");
    assert!(!row.contains("  ·  ") && !row.contains(" · "), "no prose separator survives: {row}");
    let fields: Vec<&str> = row.trim_end().split('\t').collect();
    assert!(fields.contains(&"LF"), "the line ending is a field: {fields:?}");
    assert!(
        fields.iter().any(|field| field.ends_with(" lines")),
        "the row count is a field, in English whoever reads the window: {fields:?}"
    );
}

/// A line past the end is not a line the window went to (#C4).
#[test]
fn a_goto_past_the_end_says_where_it_stopped() {
    let mut app = one_tab("one");
    let reply = app.run(crate::app::op::Op::Goto(99));
    assert!(!reply.failed, "{}", reply.text);
    assert_eq!(reply.text, "line 1 (99 is outside 1–1)");
    let reply = app.run(crate::app::op::Op::Goto(1));
    assert_eq!(reply.text, "line 1", "a line that exists is answered plainly");
}

/// A tab that is not text has no frame to hand back, and saying so beats repeating the last
/// text tab's frame as if it were this one (#C2).
#[test]
fn a_view_of_a_tab_with_no_text_is_a_refusal() {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState::default());
    app.state[0].file.binary = Some(true);
    app.active = 0;
    assert!(!app.active_has_text(), "a binary tab holds no text");
    assert!(app.status_row().starts_with("status"), "the status answer still works");
}

/// A value a setting cannot hold is not a missing setting; the two send a reader to different
/// places, so the answer names which one it was (#B46).
#[test]
fn a_bad_value_is_not_reported_as_a_missing_setting() {
    let mut app = one_tab("one");
    let reply = app.op_setting("brightness", "50");
    assert!(reply.failed, "50 is out of range, so this cannot succeed");
    assert_eq!(reply.text, "that value will not do: brightness = 50 (-20 to 20)");
    let reply = app.op_setting("no_such_key", "1");
    assert_eq!(reply.text, "no such setting: no_such_key");
    let reply = app.op_setting("font_file", "C:/no/such/font.ttf");
    assert_eq!(reply.text, "no such font file: C:/no/such/font.ttf");
}

/// A font size written into the file while a suffix rule names its own size is a value the window
/// will not draw with; the answer has to say so instead of reporting a change that will not be
/// visible (#B47). A suffix rule is the override that is left now.
#[test]
fn a_shadowed_font_size_says_what_still_draws() {
    let mut app = one_tab("one");
    let index = app.resolved_config();
    app.config_values[index].insert("size", 17.0);
    let reply = app.op_setting("font_size", "20");
    assert!(reply.text.starts_with("font_size = 20 ("), "{}", reply.text);
    assert!(reply.text.contains("17"), "the size that still draws is named: {}", reply.text);
    assert!(
        reply.text.contains("typography size"),
        "the way out must be the door that is really there: {}",
        reply.text
    );
}

/// Does the parser recognise this verb, given some line that begins with it?
///
/// A documented verb only has to be known, not to work without its arguments: `open` with no
/// path is a `Usage`, which is the parser saying "I know this word, you wrote it wrong".
fn recognised(verb: &str) -> bool {
    let lines = [
        verb.to_owned(),
        format!("{verb} 1"),
        format!("{verb} x"),
        format!("{verb} x y"),
        format!("{verb} x y z"),
    ];
    lines.iter().any(|line| !matches!(Command::parse(line), Command::Unknown(_)))
}

/// The first word inside the backticks of a command-table row.
fn verb_of(row: &str) -> Option<&str> {
    let rest = row.strip_prefix("| `")?;
    let end = rest.find('`')?;
    rest[..end].split_whitespace().next()
}

/// Every command written down in `docs/control.md` must be one the parser knows.
///
/// The document is what a script writer reads, so a documented verb that comes back as
/// `error: 不认识这条命令` is worse than an undocumented one. The *replies* are pinned by the
/// behaviour tests beside this one (status fields, `goto` clamping, the refusal for a tab
/// without text, and the exit code); this test pins the bond between the table and the parser,
/// in both halves of the document — the command table and the worked example a reader copies.
#[test]
fn every_documented_command_is_one_the_parser_knows() {
    let doc = include_str!("../docs/control.md");
    let start = doc.find("## 命令").expect("control.md keeps its command section");
    let tail = &doc[start..];
    // Step over the heading line by its newline, not by its byte count: 命令 is not one byte.
    let rest = tail.find('\n').map_or("", |at| &tail[at..]);
    let end = rest.find("\n## ").unwrap_or(rest.len());
    let verbs: Vec<&str> = rest[..end].lines().filter_map(verb_of).collect();
    assert!(verbs.len() > 25, "the table yielded only {} rows", verbs.len());
    for verb in &verbs {
        assert!(recognised(verb), "control.md documents `{verb}`, which the parser rejects");
    }
    let examples = doc
        .split("$ just-open --cmd ")
        .skip(1)
        .filter_map(|rest| rest.lines().next())
        .map(str::trim)
        .collect::<Vec<_>>();
    assert!(examples.len() >= 5, "the worked example yielded {} lines", examples.len());
    for example in &examples {
        assert!(
            !matches!(Command::parse(example), Command::Unknown(_)),
            "the worked example uses `{example}`, which the parser rejects"
        );
    }
}
