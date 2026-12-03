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
