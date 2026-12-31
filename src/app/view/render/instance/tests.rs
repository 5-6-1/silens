use super::*;

fn fixture(name: &str, text: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("silens-instance-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path
}

fn identity(app: &App, index: usize) -> *const () {
    let render = app.state[index].instance.as_ref().unwrap().render.as_ref();
    render as *const dyn crate::configure::Render as *const ()
}

#[test]
fn each_tab_keeps_its_instance_when_the_active_tab_changes() {
    let mut app = crate::App::new();
    app.open(fixture("first.md", "# First\n"));
    app.ensure_instance();
    let first_index = app.active;
    let first = identity(&app, first_index);

    app.open(fixture("second.md", "# Second\n"));
    app.ensure_instance();
    assert_ne!(first_index, app.active);
    assert_ne!(identity(&app, app.active), first, "each open file has its own instance");

    app.focus_tab(first_index);
    app.ensure_instance();
    assert_eq!(identity(&app, first_index), first, "returning reuses the tab's instance");
    assert!(app.state[first_index + 1].instance.is_some(), "the inactive tab keeps its instance");
}

#[test]
fn choosing_another_configuration_releases_the_instance_at_the_switch() {
    let mut app = crate::App::new();
    app.open(fixture("switch.md", "# Switch\n"));
    app.ensure_instance();
    let index = app.active;
    assert!(app.state[index].instance.is_some());

    let plain = crate::CONFIGURES.iter().position(|one| one.name() == "默认").unwrap();
    app.choose_config(plain);
    assert!(
        app.state[index].instance.is_none(),
        "the old instance is gone at the switch, not at the next repaint"
    );
}

#[test]
fn refreshing_keeps_the_same_instance_alive() {
    let mut app = crate::App::new();
    app.open(fixture("refresh.md", "# Refresh\n"));
    app.ensure_instance();
    let before = identity(&app, app.active);

    app.refresh_instance();
    assert_eq!(identity(&app, app.active), before);
}

#[test]
fn closing_a_tab_drops_only_its_own_instance() {
    let mut app = crate::App::new();
    app.open(fixture("closed.md", "# Closed\n"));
    app.ensure_instance();
    app.open(fixture("kept.md", "# Kept\n"));
    app.ensure_instance();
    let kept = identity(&app, app.active);

    app.close(0);
    assert_eq!(app.tabs.len(), 1);
    assert_eq!(identity(&app, 0), kept);
}

#[test]
fn releasing_an_instance_cancels_the_view_work_but_keeps_file_work() {
    let mut app = crate::App::new();
    app.open(fixture("work.md", "# Work\n"));
    let index = app.active;
    app.ensure_instance();
    app.state[index].edit.hash_job = Some(crate::app::job::Job::ready("hash", 42));
    app.state[index].view.outline_job = Some(crate::app::job::Job::ready("outline", Vec::new()));

    app.release_instance(index);
    assert!(app.state[index].instance.is_none());
    assert!(app.state[index].view.outline_job.is_none());
    let hash = app.state[index].edit.hash_job.as_mut().expect("file hash job outlives the view");
    assert_eq!(hash.poll(), crate::app::job::Polled::Done(42));
}

#[test]
fn releasing_every_instance_cancels_all_view_work_but_keeps_file_work() {
    let mut app = crate::App::new();
    for name in ["one.md", "two.md"] {
        app.open(fixture(name, "# Work\n"));
        app.ensure_instance();
        let index = app.active;
        app.state[index].edit.hash_job = Some(crate::app::job::Job::ready("hash", 42));
        app.state[index].view.outline_job =
            Some(crate::app::job::Job::ready("outline", Vec::new()));
    }

    app.release_instances();
    for state in &mut app.state {
        assert!(state.instance.is_none());
        assert!(state.view.outline_job.is_none());
        let hash = state.edit.hash_job.as_mut().expect("file hash job survives");
        assert_eq!(hash.poll(), crate::app::job::Polled::Done(42));
    }
}

#[test]
fn choosing_another_configuration_keeps_the_file_hash_and_history() {
    let mut app = crate::App::new();
    app.open(fixture("history.md", "abc"));
    app.ensure_instance();
    let index = app.active;
    let mut doc = crate::app::doc::Doc::new("abc".to_owned());
    doc.commit(0, &[crate::app::doc::TextEdit::new(0, 0, "x")]).expect("edit applies");
    app.state[index].edit.editor = Some(doc);
    app.state[index].edit.hash_job = Some(crate::app::job::Job::ready("hash", 42));
    let plain = crate::CONFIGURES.iter().position(|one| one.name() == "默认").unwrap();

    app.choose_config(plain);

    assert!(app.state[index].instance.is_none());
    assert!(app.state[index].edit.hash_job.is_some(), "a hash is file work, not view state");
    let doc = app.state[index].edit.editor.as_mut().expect("the document stays open");
    assert!(doc.undo(), "the undo history survives the configuration switch");
    assert_eq!(doc.text(), "abc");
}

#[path = "tests/instance_parameter_tests.rs"]
mod instance_parameter_tests;
#[path = "tests/session_state_tests.rs"]
mod session_state_tests;
#[path = "tests/session_tests.rs"]
mod session_tests;
