//! The plain key session is lent to a frame by the active tab's configuration instance.

use super::*;
use crate::configure::plain::keys::helix::Range;
use crate::configure::plain::keys::multi;
use crate::configure::plain::session;

fn plain_config() -> usize {
    crate::CONFIGURES.iter().position(|one| one.name() == "默认").expect("the plain configuration")
}

fn point(at: usize) -> Range {
    Range::point(at)
}

#[test]
fn each_tab_lends_its_own_plain_session() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();

    app.open(fixture("session-first.txt", "alpha"));
    let first = app.active;
    app.choose_config(plain_config());
    let owner = app.open_plain_session(&ctx).expect("the plain body lends a session");
    session::with(&ctx, |session| session.multi.push(point(1)));
    app.close_plain_session(&ctx, Some(owner));

    app.open(fixture("session-second.txt", "beta"));
    let second = app.active;
    app.choose_config(plain_config());
    let owner = app.open_plain_session(&ctx).expect("the plain body lends a session");
    session::with(&ctx, |session| {
        assert!(session.multi.is_empty(), "a new tab starts without the first tab's cursors");
        session.multi.push(point(2));
    });
    app.close_plain_session(&ctx, Some(owner));

    app.focus_tab(first);
    let owner = app.open_plain_session(&ctx).expect("the first tab still has its instance");
    session::with(&ctx, |session| assert_eq!(session.multi, vec![point(1)]));
    app.close_plain_session(&ctx, Some(owner));

    app.focus_tab(second);
    let owner = app.open_plain_session(&ctx).expect("the second tab still has its instance");
    session::with(&ctx, |session| assert_eq!(session.multi, vec![point(2)]));
    app.close_plain_session(&ctx, Some(owner));
    assert_eq!(multi::extras(&ctx), vec![point(2)], "the slot shows the tab the frame ended on");
}

#[test]
fn a_frame_that_switches_tabs_drops_the_old_session() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.open(fixture("switch-from.txt", "alpha"));
    let first = app.active;
    app.choose_config(plain_config());
    let owner = app.open_plain_session(&ctx).unwrap();
    session::with(&ctx, |session| session.multi.push(point(1)));
    app.close_plain_session(&ctx, Some(owner));

    app.open(fixture("switch-to.txt", "beta"));
    let second = app.active;
    app.choose_config(plain_config());
    let owner = app.open_plain_session(&ctx).unwrap();
    session::with(&ctx, |session| session.multi.push(point(2)));
    app.focus_tab(first);
    app.close_plain_session(&ctx, Some(owner));

    // The second tab's frame state was dropped rather than given to the first tab.
    app.focus_tab(second);
    let owner = app.open_plain_session(&ctx).unwrap();
    session::with(&ctx, |session| {
        assert!(session.multi.is_empty(), "the switched-away tab does not inherit the old cursors")
    });
    app.close_plain_session(&ctx, Some(owner));
}

#[test]
fn switching_configuration_drops_the_installed_plain_session() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    let plain = plain_config();
    let markdown =
        crate::CONFIGURES.iter().position(|one| one.name() == "Markdown").expect("markdown exists");
    app.open(fixture("switch-config.md", "# Title\n"));
    app.choose_config(plain);
    let owner = app.open_plain_session(&ctx).unwrap();
    session::with(&ctx, |session| session.multi.push(point(0)));

    app.choose_config(markdown);
    app.close_plain_session(&ctx, Some(owner));
    app.ensure_instance();
    assert!(multi::extras(&ctx).is_empty(), "the old cursors are gone with the old instance");

    app.choose_config(plain);
    let owner = app.open_plain_session(&ctx).unwrap();
    session::with(&ctx, |session| {
        assert!(session.multi.is_empty(), "a fresh plain instance starts empty")
    });
    app.close_plain_session(&ctx, Some(owner));
}

#[test]
fn a_configuration_without_a_plain_body_lends_nothing() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.open(fixture("session-data.json", "{\"a\": 1}"));
    assert!(app.open_plain_session(&ctx).is_none(), "json owns no plain key session");
    assert!(multi::extras(&ctx).is_empty());
}

#[test]
fn each_tab_keeps_its_own_helix_mode_prompt_and_card() {
    use crate::configure::plain::keys::helix_menu::Menu;
    use crate::configure::plain::keys::helix_run;
    use crate::configure::plain::keys::helix_search::{Prompt, State};

    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.open(fixture("helix-first.txt", "alpha"));
    let first = app.active;
    app.choose_config(plain_config());
    let owner = app.open_plain_session(&ctx).expect("the plain body lends a session");
    helix_run::publish(&ctx, true);
    helix_run::set_search_state(
        &ctx,
        State {
            prompt: Some(Prompt { forward: true, text: "alpha".into() }),
            ..Default::default()
        },
    );
    helix_run::set_menu(&ctx, Menu::space());
    app.close_plain_session(&ctx, Some(owner));

    app.open(fixture("helix-second.txt", "beta"));
    let second = app.active;
    app.choose_config(plain_config());
    let owner = app.open_plain_session(&ctx).expect("the plain body lends a session");
    assert!(!helix_run::enabled(&ctx), "the second tab does not inherit helix mode");
    assert!(helix_run::search_state(&ctx).prompt.is_none(), "nor the first tab's prompt");
    assert!(helix_run::menu(&ctx).is_none(), "nor its open card");
    helix_run::publish(&ctx, true);
    helix_run::set_menu(&ctx, Menu::goto());
    app.close_plain_session(&ctx, Some(owner));

    app.focus_tab(first);
    let owner = app.open_plain_session(&ctx).expect("the first tab still has its instance");
    assert!(helix_run::enabled(&ctx), "the first tab's helix mode comes back");
    assert_eq!(
        helix_run::search_state(&ctx).prompt.map(|prompt| prompt.text),
        Some("alpha".to_owned()),
        "its prompt is restored"
    );
    assert!(
        helix_run::menu(&ctx).is_some_and(|menu| !menu.is_goto()),
        "its own card, not the other tab's"
    );
    app.close_plain_session(&ctx, Some(owner));

    app.focus_tab(second);
    let owner = app.open_plain_session(&ctx).expect("the second tab still has its instance");
    assert!(helix_run::enabled(&ctx));
    assert!(helix_run::menu(&ctx).is_some_and(|menu| menu.is_goto()));
    app.close_plain_session(&ctx, Some(owner));
}

#[test]
fn a_pending_burst_belongs_to_its_own_tab() {
    use crate::configure::plain::keys::helix_burst;

    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.open(fixture("burst-first.txt", "alpha"));
    let first = app.active;
    app.choose_config(plain_config());
    let owner = app.open_plain_session(&ctx).expect("the plain body lends a session");
    let (one, ..) = helix_burst::next(&ctx, vec!['g', 'w'], false, false, false);
    assert_eq!(one, vec!['g'], "only the first press of a burst is resolved now");
    assert!(helix_burst::pending(&ctx), "the rest waits for the next pass");
    app.close_plain_session(&ctx, Some(owner));

    app.open(fixture("burst-second.txt", "beta"));
    let second = app.active;
    app.choose_config(plain_config());
    let owner = app.open_plain_session(&ctx).expect("the plain body lends a session");
    assert!(
        !helix_burst::pending(&ctx),
        "the second tab starts without the first tab's queued keys"
    );
    helix_burst::next(&ctx, vec!['x'], false, false, false);
    assert!(!helix_burst::pending(&ctx));
    app.close_plain_session(&ctx, Some(owner));

    app.focus_tab(first);
    let owner = app.open_plain_session(&ctx).expect("the first tab still has its instance");
    assert!(helix_burst::pending(&ctx), "the first tab's burst is still waiting");
    let (rest, ..) = helix_burst::next(&ctx, vec![], false, false, false);
    assert_eq!(rest, vec!['w'], "its next press resumes where it stopped");
    assert!(!helix_burst::pending(&ctx));
    app.close_plain_session(&ctx, Some(owner));
    app.focus_tab(second);
}

#[test]
fn each_tab_keeps_its_own_prompt_card_and_pending_keys() {
    use crate::configure::plain::keys::{
        helix_command, helix_insert_keys, helix_label, helix_match, helix_picker,
    };

    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.open(fixture("prompt-first.txt", "alpha"));
    let first = app.active;
    app.choose_config(plain_config());
    let owner = app.open_plain_session(&ctx).expect("the plain body lends a session");
    let _ = helix_command::keys(&ctx, &[':'], false, false, false);
    let _ = helix_command::keys(&ctx, &['w'], false, false, false);
    helix_label::open(&ctx);
    helix_picker::open(&ctx, std::env::temp_dir());
    session::with(&ctx, |session| session.wants_register = true);
    helix_insert_keys::want_completion(&ctx);
    session::with(&ctx, |session| session.match_stage = Some(helix_match::Stage::Verb));
    assert_eq!(helix_command::text(&ctx), "w");
    app.close_plain_session(&ctx, Some(owner));

    app.open(fixture("prompt-second.txt", "beta"));
    let second = app.active;
    app.choose_config(plain_config());
    let owner = app.open_plain_session(&ctx).expect("the plain body lends a session");
    assert!(!helix_command::is_open(&ctx), "the second tab has no command line");
    assert_eq!(helix_label::prompt(&ctx), None, "nor word labels");
    assert!(!helix_picker::is_open(&ctx), "nor the first tab's file picker");
    assert_eq!(helix_match::pending(&ctx), None, "nor its match-mode wait");
    assert!(!helix_insert_keys::take_register(&ctx));
    assert!(!helix_insert_keys::take_completion(&ctx));
    let _ = helix_command::keys(&ctx, &[':'], false, false, false);
    let _ = helix_command::keys(&ctx, &['q'], false, false, false);
    helix_insert_keys::want_completion(&ctx);
    assert_eq!(helix_command::text(&ctx), "q");
    assert!(helix_insert_keys::take_completion(&ctx));
    app.close_plain_session(&ctx, Some(owner));

    app.focus_tab(first);
    let owner = app.open_plain_session(&ctx).expect("the first tab still has its instance");
    assert_eq!(helix_command::text(&ctx), "w");
    assert_eq!(helix_match::pending(&ctx), Some("m"));
    assert_eq!(helix_label::prompt(&ctx).as_deref(), Some("gw:"));
    assert!(helix_picker::is_open(&ctx));
    assert!(helix_insert_keys::take_register(&ctx));
    assert!(helix_insert_keys::take_completion(&ctx));
    let _ = helix_command::keys(&ctx, &[], true, false, false);
    assert_eq!(helix_command::take(&ctx), Some(helix_command::Command::Write));
    assert_eq!(helix_command::take(&ctx), None, "a command is run once");
    app.close_plain_session(&ctx, Some(owner));
    app.focus_tab(second);
}

#[test]
fn each_tab_keeps_its_own_registers_jumps_and_view_requests() {
    use crate::app::edit::folds::FoldOp;
    use crate::configure::plain::keys::helix::Helix;
    use crate::configure::plain::keys::{
        helix_centre, helix_comment, helix_fold, helix_indent, helix_jump, helix_register,
        helix_tabs,
    };
    use std::path::Path;

    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.open(fixture("state-first.rs", "alpha"));
    let first = app.active;
    app.choose_config(plain_config());
    let owner = app.open_plain_session(&ctx).expect("the plain body lends a session");
    let mut registers = helix_register::Registers::default();
    registers.selected = Some('a');
    registers.waiting = true;
    helix_register::write_state(&ctx, registers);
    helix_jump::set_tab(&ctx, first);
    helix_jump::save(&ctx, &Helix::default());
    helix_fold::request(&ctx, FoldOp::Close);
    helix_tabs::request(&ctx, true);
    helix_centre::request(&ctx);
    helix_comment::publish(&ctx, Some(Path::new("a.rs")));
    helix_indent::publish(&ctx, Some(Path::new("a.rs")));
    session::with(&ctx, |session| {
        session.text_drag = true;
        session.pointer_jump_requested = true;
        session.pointer_jump = Some(3);
    });
    app.close_plain_session(&ctx, Some(owner));

    app.open(fixture("state-second.sql", "beta"));
    let second = app.active;
    app.choose_config(plain_config());
    let owner = app.open_plain_session(&ctx).expect("the plain body lends a session");
    session::with(&ctx, |session| {
        assert!(
            session.registers.selected.is_none() && !session.registers.waiting,
            "the second tab has not picked a register"
        );
        assert_eq!(session.jumps, Default::default(), "nor inherited the first tab's jumplist");
        assert_eq!(session.fold_request, None);
        assert_eq!(session.tab_request, None);
        assert!(!session.centre_request);
        assert_eq!(session.comment_token, None);
        assert_eq!(session.indent_unit, None);
        assert!(!session.text_drag && !session.pointer_jump_requested);
        assert_eq!(session.pointer_jump, None);
    });
    let mut registers = helix_register::Registers::default();
    registers.selected = Some('b');
    helix_register::write_state(&ctx, registers);
    helix_fold::request(&ctx, FoldOp::Open);
    helix_tabs::request(&ctx, false);
    helix_centre::request(&ctx);
    helix_comment::publish(&ctx, Some(Path::new("a.sql")));
    helix_indent::publish(&ctx, Some(Path::new("a.sql")));
    assert_eq!(helix_tabs::take(&ctx), Some(false));
    assert_eq!(helix_fold::take(&ctx), Some(FoldOp::Open));
    assert!(helix_centre::take(&ctx));
    assert!(!helix_centre::take(&ctx), "a centre request is spent once");
    session::with(&ctx, |session| {
        assert_eq!(session.comment_token, Some("--"));
        assert_eq!(session.indent_unit, Some("  "));
        assert_eq!(session.jumps, Default::default());
    });
    app.close_plain_session(&ctx, Some(owner));

    app.focus_tab(first);
    let owner = app.open_plain_session(&ctx).expect("the first tab still has its instance");
    session::with(&ctx, |session| {
        assert_eq!(session.registers.selected, Some('a'));
        assert!(session.registers.waiting);
        assert_ne!(session.jumps, Default::default(), "its jumplist came back");
        assert_eq!(session.fold_request, Some(FoldOp::Close));
        assert_eq!(session.tab_request, Some(true));
        assert!(session.centre_request);
        assert_eq!(session.comment_token, Some("//"));
        assert_eq!(session.indent_unit, Some("    "));
        assert!(session.text_drag && session.pointer_jump_requested);
        assert_eq!(session.pointer_jump, Some(3));
    });
    assert_eq!(helix_tabs::take(&ctx), Some(true));
    assert_eq!(helix_fold::take(&ctx), Some(FoldOp::Close));
    assert!(helix_centre::take(&ctx));
    app.close_plain_session(&ctx, Some(owner));
    app.focus_tab(second);
}
