//! Only a console created for this process alone is released.

use super::*;

#[test]
fn only_a_console_created_for_this_process_is_released() {
    assert!(sole_owner(1), "one attached process means the console was made for us");
    for count in [0, 2, 3, 7] {
        assert!(!sole_owner(count), "a console with {count} attached processes stays");
    }
}

#[test]
fn main_releases_the_console_before_any_entry_point_can_print() {
    let main = include_str!("../main.rs");
    let release = main
        .find("console::release_sole_console();")
        .expect("main releases a console it owns alone");
    let control = main.find("control::run_if_requested();").expect("main runs the control entry");
    let start = main.find("let _ = START.set(").expect("main starts the wall clock");
    assert!(release < start && release < control, "the console is released before anything runs");
    assert!(
        !main.contains("windows_subsystem"),
        "the console subsystem must stay: CLI, MCP and probe modes print through stdio"
    );
}
