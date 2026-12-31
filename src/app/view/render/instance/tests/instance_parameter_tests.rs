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
fn forced_values_and_global_helix_stay_outside_the_parameter_tables() {
    let mut app = crate::App::new();
    open_fixture(&mut app, "forced-values.md");
    let markdown = app.resolved_config();
    let template_before = app.config_values.clone();
    app.state.get_mut(app.active).expect("the active tab").file.forced_read_only =
        crate::ForcedReadOnly::Large;
    assert_eq!(app.active_value("readonly"), Some(1.0), "the forced value wins");

    app.set_parameter("helix", 1.0);
    app.set_parameter("helix", 0.0);
    assert_eq!(app.active_value("readonly"), Some(1.0), "programmatic force is unchanged");
    let state = app.state.get(app.active).expect("the active tab");
    assert!(
        !state.file.parameters.get(&markdown).is_some_and(|values| {
            values.contains_key("readonly") || values.contains_key("helix")
        }),
        "forced and global values must not leak into the tab's parameter table"
    );
    assert_eq!(app.config_values, template_before, "the template is untouched");
}

#[test]
fn a_tab_rule_is_edited_in_place_without_touching_the_template() {
    let mut app = crate::App::new();
    open_fixture(&mut app, "rule.md");
    let template_before = app.config_values.clone();
    let mut rule = crate::configure::ParameterValues::new();
    rule.insert("size", crate::configure::ParameterValue::Number(18.0));
    app.state.get_mut(app.active).expect("the active tab").file.values = Some(rule);
    assert_eq!(app.active_value("size"), Some(18.0), "the rule outranks the template");

    app.set_parameter("size", 22.0);
    assert_eq!(app.active_value("size"), Some(22.0));
    let rule = app
        .state
        .get(app.active)
        .and_then(|state| state.file.values.as_ref())
        .expect("the rule stays");
    assert_eq!(rule.number("size"), Some(22.0));
    assert_eq!(app.config_values, template_before, "a rule edit does not rewrite the template");
}

#[test]
fn only_ui_handlers_call_the_user_parameter_setter() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut sources = Vec::new();
    collect(&root.join("src"), &mut sources);
    let mut callers = Vec::new();
    for path in sources {
        let relative =
            path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let production = text.split("#[cfg(test)]").next().unwrap_or("");
        if !production.contains(".set_parameter(") {
            continue;
        }
        let allowed =
            relative == "src/app/view/render/parameters.rs" || relative.starts_with("src/app/ui/");
        if !allowed {
            callers.push(relative);
        }
    }
    assert!(
        callers.is_empty(),
        "programmatic code must not call the user-intent setter: {callers:?}"
    );

    fn collect(dir: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if path.file_name().and_then(|n| n.to_str()) != Some("tests") {
                    collect(&path, files);
                }
                continue;
            }
            let is_test =
                path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with("_tests.rs"));
            if path.extension().and_then(|e| e.to_str()) == Some("rs") && !is_test {
                files.push(path);
            }
        }
    }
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
