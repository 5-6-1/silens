//! Helix modes, prompts, cards and view requests stay inside their tab's plain session.

use super::*;

fn plain_config() -> usize {
    crate::CONFIGURES.iter().position(|one| one.name() == "默认").expect("the plain configuration")
}

#[test]
fn each_tab_keeps_its_own_helix_mode_prompt_and_card() {
    use crate::configure::plain::keys::helix_menu::Menu;
    use crate::configure::plain::keys::helix_run;
    use crate::configure::plain::keys::helix_search::{Prompt, State};

    let mut app = crate::App::new();
    app.open(fixture("helix-first.txt", "alpha"));
    let first = app.active;
    app.choose_config(plain_config());
    app.ensure_instance();
    {
        let session = app.session_mut().expect("the first instance");
        helix_run::publish(session, true);
        helix_run::set_search_state(
            session,
            State {
                prompt: Some(Prompt { forward: true, text: "alpha".into() }),
                ..Default::default()
            },
        );
        helix_run::set_menu(session, Menu::space());
    }

    app.open(fixture("helix-second.txt", "beta"));
    let second = app.active;
    app.choose_config(plain_config());
    app.ensure_instance();
    {
        let session = app.session();
        let session = session.expect("the second instance");
        assert!(!helix_run::enabled(session), "the second tab does not inherit helix mode");
        assert!(helix_run::search_state(session).prompt.is_none(), "nor the first tab's prompt");
        assert!(helix_run::menu(session).is_none(), "nor its open card");
    }
    {
        let session = app.session_mut().expect("the second instance");
        helix_run::publish(session, true);
        helix_run::set_menu(session, Menu::goto());
    }

    app.focus_tab(first);
    {
        let session = app.session();
        let session = session.expect("the first instance");
        assert!(helix_run::enabled(session), "the first tab's helix mode comes back");
        assert_eq!(
            helix_run::search_state(session).prompt.map(|prompt| prompt.text),
            Some("alpha".to_owned()),
            "its prompt is restored"
        );
        assert!(
            helix_run::menu(session).is_some_and(|menu| !menu.is_goto()),
            "its own card, not the other tab's"
        );
    }

    app.focus_tab(second);
    {
        let session = app.session();
        let session = session.expect("the second instance");
        assert!(helix_run::enabled(session));
        assert!(helix_run::menu(session).is_some_and(|menu| menu.is_goto()));
    }
}

#[test]
fn each_tab_keeps_its_own_prompt_card_and_pending_keys() {
    use crate::configure::plain::keys::{
        helix_command, helix_insert_keys, helix_label, helix_match, helix_picker,
    };

    let mut app = crate::App::new();
    app.open(fixture("prompt-first.txt", "alpha"));
    let first = app.active;
    app.choose_config(plain_config());
    app.ensure_instance();
    {
        let session = app.session_mut().expect("the first instance");
        let _ = helix_command::keys(session, &[':'], false, false, false);
        let _ = helix_command::keys(session, &['w'], false, false, false);
        helix_label::open(session);
        helix_picker::open(session, std::env::temp_dir());
        session.wants_register = true;
        helix_insert_keys::want_completion(session);
        session.match_stage = Some(helix_match::Stage::Verb);
    }
    assert_eq!(helix_command::text(app.session().expect("the first instance")), "w");

    app.open(fixture("prompt-second.txt", "beta"));
    let second = app.active;
    app.choose_config(plain_config());
    app.ensure_instance();
    {
        let session = app.session();
        let session = session.expect("the second instance");
        assert!(!helix_command::is_open(session), "the second tab has no command line");
        assert_eq!(helix_label::prompt(session), None, "nor word labels");
        assert!(!helix_picker::is_open(session), "nor the first tab's file picker");
        assert_eq!(helix_match::pending(session), None, "nor its match-mode wait");
    }
    {
        let session = app.session_mut().expect("the second instance");
        assert!(!helix_insert_keys::take_register(session));
        assert!(!helix_insert_keys::take_completion(session));
        let _ = helix_command::keys(session, &[':'], false, false, false);
        let _ = helix_command::keys(session, &['q'], false, false, false);
        helix_insert_keys::want_completion(session);
    }
    assert_eq!(helix_command::text(app.session().expect("the second instance")), "q");
    assert!(helix_insert_keys::take_completion(app.session_mut().expect("the second instance")));

    app.focus_tab(first);
    {
        let session = app.session();
        let session = session.expect("the first instance");
        assert_eq!(helix_command::text(session), "w");
        assert_eq!(helix_match::pending(session), Some("m"));
        assert_eq!(helix_label::prompt(session).as_deref(), Some("gw:"));
        assert!(helix_picker::is_open(session));
    }
    {
        let session = app.session_mut().expect("the first instance");
        assert!(helix_insert_keys::take_register(session));
        assert!(helix_insert_keys::take_completion(session));
        let _ = helix_command::keys(session, &[], true, false, false);
        assert_eq!(helix_command::take(session), Some(helix_command::Command::Write));
        assert_eq!(helix_command::take(session), None, "a command is run once");
    }
    app.focus_tab(second);
}

#[test]
fn each_tab_keeps_its_own_registers_jumps_and_view_requests() {
    use crate::configure::plain::keys::helix::Helix;
    use crate::configure::plain::keys::{
        helix_centre, helix_comment, helix_fold, helix_indent, helix_jump, helix_register,
        helix_tabs,
    };
    use crate::fold_op::FoldOp;
    use std::path::Path;

    let mut app = crate::App::new();
    app.open(fixture("state-first.rs", "alpha"));
    let first = app.active;
    app.choose_config(plain_config());
    app.ensure_instance();
    {
        let session = app.session_mut().expect("the first instance");
        let mut registers = helix_register::Registers::default();
        registers.selected = Some('a');
        registers.waiting = true;
        helix_register::write_state(session, registers);
        helix_jump::set_tab(session, first);
        helix_jump::save(session, &Helix::default());
        helix_fold::request(session, FoldOp::Close);
        helix_tabs::request(session, true);
        helix_centre::request(session);
        helix_comment::publish(session, Some(Path::new("a.rs")));
        helix_indent::publish(session, Some(Path::new("a.rs")));
        session.text_drag = true;
        session.pointer_jump_requested = true;
        session.pointer_jump = Some(3);
    }

    app.open(fixture("state-second.sql", "beta"));
    let second = app.active;
    app.choose_config(plain_config());
    app.ensure_instance();
    {
        let session = app.session();
        let session = session.expect("the second instance");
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
    }
    {
        let session = app.session_mut().expect("the second instance");
        let mut registers = helix_register::Registers::default();
        registers.selected = Some('b');
        helix_register::write_state(session, registers);
        helix_fold::request(session, FoldOp::Open);
        helix_tabs::request(session, false);
        helix_centre::request(session);
        helix_comment::publish(session, Some(Path::new("a.sql")));
        helix_indent::publish(session, Some(Path::new("a.sql")));
    }
    {
        let session = app.session_mut().expect("the second instance");
        assert_eq!(helix_tabs::take(session), Some(false));
        assert_eq!(helix_fold::take(session), Some(FoldOp::Open));
        assert!(helix_centre::take(session));
        assert!(!helix_centre::take(session), "a centre request is spent once");
    }
    {
        let session = app.session();
        let session = session.expect("the second instance");
        assert_eq!(session.comment_token, Some("--"));
        assert_eq!(session.indent_unit, Some("  "));
        assert_eq!(session.jumps, Default::default());
    }

    app.focus_tab(first);
    {
        let session = app.session();
        let session = session.expect("the first instance");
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
    }
    {
        let session = app.session_mut().expect("the first instance");
        assert_eq!(helix_tabs::take(session), Some(true));
        assert_eq!(helix_fold::take(session), Some(FoldOp::Close));
        assert!(helix_centre::take(session));
    }
    app.focus_tab(second);
}

#[test]
fn a_checked_out_language_session_returns_to_its_tab() {
    let mut app = crate::App::new();
    app.open(fixture("lsp-session.txt", "fn main() {}"));
    app.choose_config(plain_config());
    app.ensure_instance();
    let id = app.lsp_session_id().expect("a leased instance owns a language session");
    assert_ne!(id, 0, "a vacant session is never stored in a tab");

    let ran = app.with_lsp_session(|_, session| {
        assert!(session.checked_out, "the handler works on the checked-out session");
        session.hover_scroll_fresh = true;
    });
    assert_eq!(ran, Some(()), "the handler runs on the tab's session");
    let back = app.lsp_session().expect("a session handed back stays with its tab");
    assert_eq!(back.id, id);
    assert!(back.hover_scroll_fresh, "the handed-back state is kept");

    let mut session = app.take_lsp_session(id).expect("the session is checked out");
    assert!(app.lsp_session().is_none(), "a checked-out session is not handed out again");
    assert!(app.take_lsp_session(id).is_none(), "not even by id");
    session.hover_scroll_fresh = false;
    app.put_lsp_session(session);
    let back = app.lsp_session().expect("the session is back in its tab");
    assert_eq!(back.id, id);
    assert!(!back.checked_out);
    assert!(!back.hover_scroll_fresh);
}
