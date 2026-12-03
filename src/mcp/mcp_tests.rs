//! The MCP adapter's own tests: the wire shapes it must keep.

#[cfg(test)]
mod tests {
    use crate::mcp::mcp::*;
    use crate::mcp::mcp_subscribe::Subscriptions;
    use crate::mcp::mcp_tools::{OPTIONAL, TOOLS};
    use serde_json::json;

    /// A host that has subscribed to nothing.
    fn nobody() -> Subscriptions {
        Subscriptions::new()
    }

    #[test]
    fn every_tool_becomes_a_command_the_window_understands() {
        // The table and `Command::parse` must agree, or a tool call reaches the window as garbage.
        for tool in TOOLS {
            // Plausible values: an integer argument must look like one, or the parse check
            // would fail for the test's reasons rather than the table's.
            let args: Vec<String> = tool
                .args
                .iter()
                .map(|(_, kind)| if *kind == "integer" { "7".to_owned() } else { "x".to_owned() })
                .collect();
            let line = (tool.line)(&args);
            assert!(
                !matches!(
                    crate::control::Command::parse(&line),
                    crate::control::Command::Unknown(_)
                ),
                "{} produced {line:?}, which the window does not understand",
                tool.name
            );
        }
    }

    #[test]
    fn tools_list_covers_every_command_the_channel_has() {
        let names: Vec<&str> = TOOLS.iter().map(|tool| tool.name).collect();
        for wanted in [
            "status", "tabs", "open", "goto", "find", "outline", "select", "insert", "replace",
            "config", "syntax", "save", "close",
        ] {
            assert!(names.contains(&wanted), "{wanted} has no tool: {names:?}");
        }
    }

    #[test]
    fn an_optional_argument_is_described_but_not_demanded() {
        // A host validates tool arguments against this schema. Listing `to` as required made a
        // legal `read 10` — "from line ten on" — refusable before it ever reached the window.
        let specs = tool_specs();
        let read = specs.iter().find(|spec| spec["name"] == json!("read")).expect("the read tool");
        assert_eq!(read["inputSchema"]["required"], json!(["from"]));
        assert!(read["inputSchema"]["properties"].get("to").is_some(), "still described");
        let history =
            specs.iter().find(|spec| spec["name"] == json!("history")).expect("the history tool");
        assert_eq!(history["inputSchema"]["required"], json!([]));
    }

    #[test]
    fn the_channel_commands_only_mcp_knew_are_now_tools() {
        // `outline on|off` and `settings get` existed on `--cmd` and nowhere else, so a host could
        // not reach them at all.
        for name in ["outline_on", "outline_off", "settings_get"] {
            assert!(TOOLS.iter().any(|tool| tool.name == name), "{name} has no tool entry");
        }
        let specs = tool_specs();
        let outline_on =
            specs.iter().find(|spec| spec["name"] == json!("outline_on")).expect("outline_on");
        assert!(
            outline_on["inputSchema"]["properties"]
                .as_object()
                .is_some_and(|properties| properties.is_empty())
        );
    }

    #[test]
    fn an_unknown_method_is_a_jsonrpc_error_not_a_silent_drop() {
        let reply = dispatch("nonsense", &json!({}), &json!(7), &nobody()).expect("a reply");
        assert_eq!(reply["error"]["code"], -32601);
        assert_eq!(reply["id"], 7);
    }

    #[test]
    fn an_unknown_tool_names_itself_in_the_error() {
        let reply = tool_call(&json!({"params": {"name": "explode"}}), &json!(1));
        assert_eq!(reply["error"]["code"], -32602);
        assert!(reply["error"]["message"].as_str().unwrap().contains("explode"));
    }

    #[test]
    fn a_missing_argument_is_reported_rather_than_sent_as_empty() {
        let reply = tool_call(&json!({"params": {"name": "goto", "arguments": {}}}), &json!(2));
        assert_eq!(reply["error"]["code"], -32602);
    }

    #[test]
    fn the_first_poll_is_silent_and_later_changes_are_named() {
        let one = "*0\tclean\t默认\ta.txt";
        let first = Some((one.to_owned(), one.to_owned()));
        assert_eq!(transition(&None, one), None, "no baseline yet");
        assert_eq!(transition(&first, one), None);
        assert_eq!(
            transition(&first, "*0\tdirty\t默认\ta.txt"),
            Some("dirty_changed"),
            "same active tab, the dirty flag moved"
        );
        assert_eq!(
            transition(&first, "*1\tclean\t默认\tb.txt\n0\tclean\t默认\ta.txt"),
            Some("active_changed")
        );
    }
    #[test]
    fn initialize_answers_with_the_protocol_and_capabilities() {
        let reply = dispatch("initialize", &json!({}), &json!(0), &nobody()).expect("a reply");
        assert_eq!(reply["result"]["protocolVersion"], PROTOCOL);
        assert!(reply["result"]["capabilities"]["tools"].is_object());
    }

    #[test]
    fn a_version_the_host_names_is_spoken_back() {
        let asked = |version: &str| json!({"params": {"protocolVersion": version}});
        assert_eq!(spoken(&asked("2025-06-18")), "2025-06-18");
        assert_eq!(spoken(&asked("2024-11-05")), "2024-11-05");
        assert_eq!(spoken(&asked("1999-01-01")), PROTOCOL, "an unknown version gets ours");
        assert_eq!(spoken(&json!({})), PROTOCOL);
    }

    #[test]
    fn an_optional_argument_left_out_is_not_an_error() {
        let read = TOOLS.iter().find(|tool| tool.name == "read").expect("the read tool");
        assert_eq!((read.line)(&["10".to_owned(), String::new()]), "read 10");
        assert_eq!((read.line)(&["10".to_owned(), "20".to_owned()]), "read 10 20");
        let history = TOOLS.iter().find(|tool| tool.name == "history").expect("the history tool");
        assert_eq!((history.line)(&[String::new()]), "history");
        assert!(OPTIONAL.contains(&"to") && OPTIONAL.contains(&"count"));
    }

    #[test]
    fn only_a_refusal_is_an_error_to_a_host() {
        assert!(refused("error: 保存失败：拒绝访问。\n"));
        assert!(!refused("matches\t0\n"), "an empty result is an answer");
        assert!(!refused("0\t没有打开的标签\n"), "no tabs is a state, not a failure");
        assert!(!refused("ok saved\n"));
    }

    /// The wire half of subscribing: a known uri is accepted, an unknown one is `-32602`.
    #[test]
    fn subscribing_over_the_wire_answers_the_protocol_codes() {
        let set = nobody();
        let call = |uri: &str, method: &str| {
            let request = json!({"params": {"uri": uri}});
            dispatch(method, &request, &json!(1), &set).expect("a reply")
        };
        assert!(call("justopen://tabs", "resources/subscribe")["result"].is_object());
        assert_eq!(call("justopen://nope", "resources/subscribe")["error"]["code"], -32602);
        assert!(call("justopen://tabs", "resources/unsubscribe")["result"].is_object());
    }

    #[test]
    fn a_subscribe_without_a_uri_is_a_bad_request() {
        let reply = dispatch("resources/subscribe", &json!({}), &json!(2), &nobody());
        assert_eq!(reply.expect("a reply")["error"]["code"], -32602);
    }
}
