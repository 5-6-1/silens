//! The built program owns no console window; the printing entry points borrow stdio on demand.

#[test]
fn the_built_binary_uses_the_gui_subsystem() {
    let main = include_str!("../main.rs");
    assert!(
        main.contains("#![cfg_attr(all(not(test), windows), windows_subsystem = \"windows\")]"),
        "a console subsystem creates a window before `main` runs, which flashes on every launch"
    );
}

#[test]
fn main_attaches_stdio_before_any_entry_point_can_print() {
    let main = include_str!("../main.rs");
    let attach = main.find("console::attach_stdio();").expect("main prepares stdio");
    let control = main.find("control::run_if_requested();").expect("main runs the control entry");
    let start = main.find("let _ = START.set(").expect("main starts the wall clock");
    assert!(attach < start && attach < control, "stdio is ready before anything runs");
    assert!(!main.contains("release_sole_console"), "there is no console window left to release");
}

#[test]
fn the_system_theme_query_never_shows_a_console_window() {
    let query = include_str!("../theme/theme_system.rs");
    assert!(
        query.contains("creation_flags(0x0800_0000)"),
        "`reg.exe` is a console program and would flash its own window without CREATE_NO_WINDOW"
    );
}
