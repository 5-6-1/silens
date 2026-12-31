//! Per-instance parameter tables: template edits reach future instances, never other live tabs.

use super::*;

fn fixture(name: &str) {
    let dir = std::env::temp_dir().join(format!("silens-params-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, "# Heading\n\nBody\n").unwrap();
}

fn open_fixture(app: &mut App, name: &str) {
    fixture(name);
    let dir = std::env::temp_dir().join(format!("silens-params-{}", std::process::id()));
    app.open(dir.join(name));
    app.ensure_instance();
}

#[test]
fn a_parameter_change_reaches_the_live_template_and_only_future_instances() {
    let mut app = crate::App::new();
    open_fixture(&mut app, "first.md");
    let first = app.active;
    open_fixture(&mut app, "second.md");
    let second = app.active;
    assert_eq!(app.active_value("outline"), Some(1.0));

    app.set_parameter("outline", 0.0);
    assert_eq!(app.active_value("outline"), Some(0.0), "the edited instance changes");
    app.focus_tab(first);
    assert_eq!(app.active_value("outline"), Some(1.0), "another live instance keeps its value");
    app.focus_tab(second);
    assert_eq!(app.active_value("outline"), Some(0.0));

    open_fixture(&mut app, "third.md");
    assert_eq!(app.active_value("outline"), Some(0.0), "a new instance copies the template");
    app.focus_tab(first);
    assert_eq!(app.active_value("outline"), Some(1.0), "existing tabs stay isolated");
}

#[test]
fn dropping_a_template_override_clears_live_instances_too() {
    let mut app = crate::App::new();
    open_fixture(&mut app, "size-first.md");
    let first = app.active;
    app.set_parameter("size", 20.0);
    assert_eq!(app.active_value("size"), Some(20.0));

    app.drop_parameter_override("size");
    assert_eq!(app.active_value("size"), None, "the live instance no longer outranks the window");
    open_fixture(&mut app, "size-second.md");
    assert_eq!(
        app.active_value("size"),
        None,
        "a new instance does not inherit the dropped override"
    );
    app.focus_tab(first);
    assert_eq!(app.active_value("size"), None);
}

#[test]
fn switching_configuration_keeps_this_tabs_private_parameter_table() {
    let mut app = crate::App::new();
    open_fixture(&mut app, "switch.md");
    let markdown = app.resolved_config();
    app.set_parameter("outline", 0.0);
    assert_eq!(app.active_value("outline"), Some(0.0));

    let plain = if markdown == 1 { 0 } else { 1 };
    app.switch_config(plain);
    app.ensure_instance();
    assert_ne!(app.resolved_config(), markdown, "the tab really left Markdown");
    app.switch_config(markdown);
    app.ensure_instance();
    assert_eq!(app.resolved_config(), markdown);
    assert_eq!(
        app.active_value("outline"),
        Some(0.0),
        "the tab's own table for Markdown survived the released instance"
    );
}

#[test]
fn a_failed_configuration_falls_back_to_default_and_reports_once() {
    let mut app = crate::App::new();
    open_fixture(&mut app, "fallback.md");
    let requested = app.resolved_config();
    assert_ne!(requested, crate::configure::PLAIN_CONFIG);
    app.release_instance(app.active);
    app.ensure_instance_for_with(app.active, |config, doc| {
        if config == requested { None } else { configure(config).render_with_session(doc) }
    });

    let instance = app
        .state
        .get(app.active)
        .and_then(|state| state.instance.as_ref())
        .expect("the default configuration takes over");
    assert_eq!(instance.config, crate::configure::PLAIN_CONFIG);
    assert_eq!(instance.failed_config, Some(requested));
    assert!(app.markdown().is_none(), "the failed renderer is not left installed");
    let name = configure(requested).name();
    assert!(
        app.notice_text().is_some_and(|text| text.contains(name)),
        "the failure names the requested configuration"
    );

    let mut builds = 0;
    app.ensure_instance_for_with(app.active, |_, _| {
        builds += 1;
        None
    });
    assert_eq!(builds, 0, "a live fallback is not rebuilt or re-reported every frame");
}

#[test]
fn when_default_also_fails_no_instance_is_installed_and_the_failure_is_reported() {
    let mut app = crate::App::new();
    open_fixture(&mut app, "both-fail.md");
    let requested = app.resolved_config();
    app.release_instance(app.active);
    app.ensure_instance_for_with(app.active, |_, _| None);

    assert!(app.state.get(app.active).and_then(|state| state.instance.as_ref()).is_none());
    let name = configure(requested).name();
    assert!(
        app.notice_text().is_some_and(|text| text.contains(name)),
        "the failure is still reported when no fallback starts"
    );
}
