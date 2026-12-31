//! Startup: the entry point, the panic log, the window size, and the mapping from
//! a suffix to a configuration.

use crate::*;

/// Record a panic before the process aborts, so a crash leaves evidence instead
/// of an empty window.
pub(crate) fn install_panic_log() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let path = std::env::temp_dir().join("silens-panic.log");
        let backtrace = std::backtrace::Backtrace::force_capture();
        let message = format!("{info}\n\n{backtrace}\n");
        let _ = std::fs::write(&path, message);
        previous(info);
    }));
}

/// Opening window size in points. `SILENS_SIZE=760x520` overrides the default,
/// which matters on a screen too small for 575x695 at the current scaling.
pub(crate) fn startup_size() -> [f32; 2] {
    // An explicit size wins: it is what a script or a screenshot run means to say.
    if let Some(spec) = std::env::var_os("SILENS_SIZE") {
        let spec = spec.to_string_lossy();
        if let Some((width, height)) = spec.split_once('x')
            && let (Ok(width), Ok(height)) = (width.trim().parse(), height.trim().parse())
        {
            return [width, height];
        }
        return [
            crate::app::view::window_size::DEFAULT.0,
            crate::app::view::window_size::DEFAULT.1,
        ];
    }
    // Otherwise the window the reader left, and on the first launch a size that fits a screen.
    match crate::app::view::window_size::saved() {
        Some(state) => state.size,
        None => {
            [crate::app::view::window_size::DEFAULT.0, crate::app::view::window_size::DEFAULT.1]
        }
    }
}

/// The normal outer origin last left by the reader, in points. First launches have none.
pub(crate) fn startup_position() -> Option<[f32; 2]> {
    crate::app::view::window_size::saved()?.position
}

/// The path this launch opens: the first argument that is not a flag.
///
/// A relaunch puts its flag before the file (`--software <path>`), and a launch that read the
/// first argument would try to open a file called `--software` — the reader's document silently
/// replaced by the start page.
pub(crate) fn startup_path() -> Option<std::path::PathBuf> {
    // `--setup` used to open a second window that ticked packs into the `mount` line. The settings
    // file is the interface: this flag opens that file in this editor, where saving it reloads the
    // settings at once. A window that only wrote one line of a text file was a second product.
    if std::env::args().any(|argument| argument == "--setup") {
        return crate::settings::path();
    }
    path_argument(std::env::args_os().skip(1))
}

/// The first argument a program can open, given the ones it was started with.
fn path_argument(args: impl IntoIterator<Item = std::ffi::OsString>) -> Option<std::path::PathBuf> {
    args.into_iter()
        .find(|argument| !argument.to_string_lossy().starts_with("--"))
        .map(std::path::PathBuf::from)
}

/// Configurations offered on the render side, in menu order.
/// Which configuration a suffix opens with.
///
/// Order: **size first**, then a configuration the reader picked by hand for this suffix, then
/// the first configuration that claims the suffix, else plain text.
///
/// Size wins because a stored choice is about how a *kind* of file should look, while "this one
/// is 150 MB" is about what can be held in memory at all. A big file opens on the default text
/// configuration under the large-file guard, whatever the suffix's own configuration would be.
pub(crate) fn resolve_config(
    suffix: Option<&str>, size: u64, stored: &std::collections::BTreeMap<String, String>,
) -> usize {
    if size >= crate::READ_ONLY_BYTES {
        return crate::PLAIN_CONFIG;
    }
    if let Some(suffix) = suffix
        && let Some(name) = stored.get(suffix)
        && let Some(index) = crate::configure::handler_by_name(name)
    {
        return index;
    }
    let admitting = CONFIGURES.iter().position(|config| config.admits(suffix));
    if let Some(index) = admitting {
        return index;
    }
    PLAIN_CONFIG
}

/// Default parameter values for every configuration.
///
/// The window's own properties — size and family — are left out: their default is
/// `[window] font_size` / `[window] font`, and a table seeded with `13` outranked the window,
/// which is how a global property read back as a per-file one. A suffix rule may still set them.
pub(crate) fn config_defaults() -> Vec<configure::ParameterValues> {
    CONFIGURES
        .iter()
        .map(|configure| {
            configure
                .parameters()
                .into_iter()
                .filter(|parameter| {
                    !configure::typography::is_typography_key(parameter.key)
                        && parameter.key != configure::READONLY_PARAMETER.key
                        && parameter.key != configure::HELIX_PARAMETER.key
                })
                .map(|parameter| (parameter.key, parameter.default.clone()))
                .collect()
        })
        .collect()
}

/// Apply the parameters saved for each configuration.
///
/// Values are stored per configuration *name*, so renaming a configuration in the registry
/// simply means its saved values are ignored rather than applied to the wrong type. Only keys
/// the configuration still declares are kept: a knob that was removed must not come back as a
/// number nothing reads.
pub(crate) fn apply_saved_typography(
    values: &mut [configure::ParameterValues], settings: &crate::settings::Settings,
) {
    for (index, configure) in CONFIGURES.iter().enumerate() {
        let Some(saved) = settings.typography.get(configure.name()) else {
            continue;
        };
        let Some(values) = values.get_mut(index) else {
            continue;
        };
        let declared: Vec<_> = configure
            .parameters()
            .into_iter()
            .filter(|parameter| {
                parameter.key != configure::READONLY_PARAMETER.key
                    && parameter.key != configure::HELIX_PARAMETER.key
            })
            .collect();
        configure::typography::apply_saved(saved, values, &declared);
    }
}

/// Where the user's suffix mappings live: beside `settings.conf`.
pub(crate) fn mappings_path() -> Option<std::path::PathBuf> {
    let base = crate::paths::profile()?;
    Some(crate::paths::under(&base).join("mappings.conf"))
}

/// Read the mappings file, or an empty set when the reader has not written one.
pub(crate) fn load_mappings() -> configure::Mappings {
    let Some(path) = mappings_path() else {
        return configure::Mappings::default();
    };
    let Ok(text) = std::fs::read_to_string(&path) else {
        return configure::Mappings::default();
    };
    let mappings = configure::Mappings::parse(&text);
    // A mapping that silently does nothing is worse than a mapping that complains once.
    for warning in mappings.warnings() {
        eprintln!("[config] {}: {}", path.display(), warning);
    }
    if mappings.len() > 0 {
        eprintln!("[config] {}: {} suffix mappings in effect", path.display(), mappings.len());
    }
    mappings
}

/// The parameters a suffix carries of its own, from `rule.<suffix>.<key>` in the settings.
///
/// They are the tab's values, not the configuration's: `rule.log.size = 16` must size `.log`
/// without resizing every file that happens to open as 默认. Only keys the configuration
/// declares survive — a typo is ignored rather than kept in a table nothing reads, the same
/// bargain `mappings.conf` makes.
pub(crate) fn rule_values(
    suffix: Option<&str>, config: usize, settings: &crate::settings::Settings,
) -> Option<configure::ParameterValues> {
    let rules = settings.rule.get(suffix?)?;
    let declared = configure(config).parameters();
    let mut values = configure::ParameterValues::default();
    for (key, value) in rules {
        if key != configure::READONLY_PARAMETER.key
            && key != configure::HELIX_PARAMETER.key
            && let Some(parameter) = declared.iter().find(|parameter| parameter.key == key)
            && let Some(typed) = parameter.decode_number(*value)
        {
            values.insert(parameter.key, typed);
        }
    }
    (!values.is_empty()).then_some(values)
}

/// Recompute one tab's suffix rule after its file identity or configuration changes.
pub(crate) fn apply_file_rule(app: &mut App, index: usize) {
    let suffix = app.suffix_of(index);
    let config = app.resolved_config_for(index);
    let values = rule_values(suffix.as_deref(), config, &app.settings);
    if let Some(state) = app.state.get_mut(index) {
        state.file.values = values;
    }
}

/// Say what to do when the window never opened because there is no usable OpenGL.
///
/// A machine with a virtual display or an uninitialised driver fails deep inside the launcher,
/// and the raw error says nothing a reader can act on.
pub(crate) fn explain_launch_failure(error: &eframe::Error) {
    if format!("{error:?}").contains("opengl") {
        eprintln!(
            "cannot create an OpenGL context: the GPU driver or the current display output does not support OpenGL 2.0 or later.\n"
        );
        eprintln!(
            "Things to try: switch to the discrete GPU output; reseat or switch the monitor; wait a moment after a restart."
        );
    }
}

#[cfg(test)]
mod resolve_tests {
    use super::resolve_config;
    use crate::configure::{CONFIGURES, PLAIN_CONFIG};
    use std::collections::BTreeMap;

    fn stored(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
    }

    #[test]
    fn a_file_at_the_threshold_opens_read_only() {
        let empty = stored(&[]);
        assert_eq!(resolve_config(Some("md"), crate::READ_ONLY_BYTES, &empty), PLAIN_CONFIG);
        assert_eq!(resolve_config(Some("log"), crate::READ_ONLY_BYTES + 1, &empty), PLAIN_CONFIG);
        // One byte below and the suffix decides, as it always did.
        let index = resolve_config(Some("md"), crate::READ_ONLY_BYTES - 1, &empty);
        assert_eq!(CONFIGURES[index].name(), "Markdown");
    }

    #[test]
    fn size_wins_over_a_configuration_the_reader_picked_by_hand() {
        // Picking 默认 for `.md` must not make the *next* 150 MB `.md` open editable: the
        // stored choice is about a kind of file, the size is about what fits in memory.
        let chosen = stored(&[("md", "默认"), ("txt", "Markdown")]);
        assert_eq!(resolve_config(Some("md"), crate::READ_ONLY_BYTES * 2, &chosen), PLAIN_CONFIG);
        assert_eq!(resolve_config(Some("txt"), crate::READ_ONLY_BYTES + 9, &chosen), PLAIN_CONFIG);
        // Under the threshold the stored choice still applies.
        let index = resolve_config(Some("txt"), crate::READ_ONLY_BYTES - 1, &chosen);
        assert_eq!(CONFIGURES[index].name(), "Markdown");
    }

    #[test]
    fn only_the_default_configuration_declares_readonly() {
        let owners: Vec<&str> = CONFIGURES
            .iter()
            .filter(|config| config.parameters().iter().any(|p| p.key == "readonly"))
            .map(|config| config.name())
            .collect();
        assert_eq!(owners, vec!["默认"]);
    }

    #[test]
    fn a_rule_gives_its_own_suffix_values_and_nobody_else_ones() {
        // `.log` opens as 默认; the rule adds a size for that kind of file only. The configuration
        // table itself is untouched, which is the whole point: the next `.txt` stays as it was.
        let mut settings = crate::settings::Settings::default();
        assert!(settings.set("rule.log.size", "16").is_ok());
        let values = crate::app::startup::rule_values(Some("log"), PLAIN_CONFIG, &settings)
            .expect("the rule names a parameter 默认 declares");
        assert_eq!(values.number("size"), Some(16.0));
        assert_eq!(
            crate::app::startup::rule_values(Some("txt"), PLAIN_CONFIG, &settings),
            None,
            "a suffix with no rule carries nothing"
        );
    }

    #[test]
    fn a_rule_only_carries_parameters_the_configuration_declares() {
        let mut settings = crate::settings::Settings::default();
        assert!(settings.set("rule.png.zoom", "20").is_ok());
        assert!(settings.set("rule.png.nonsense", "3").is_ok());
        let image = CONFIGURES.iter().position(|config| config.name() == "图片").expect("图片");
        let values = crate::app::startup::rule_values(Some("png"), image, &settings)
            .expect("zoom is declared by 图片");
        assert_eq!(values.number("zoom"), Some(20.0));
        assert!(!values.contains_key("nonsense"));
    }

    #[test]
    fn a_rule_never_makes_a_suffix_read_only() {
        let mut settings = crate::settings::Settings::default();
        assert!(settings.set("rule.log.readonly", "1").is_ok());
        let values = crate::app::startup::rule_values(Some("log"), PLAIN_CONFIG, &settings);
        assert_eq!(values, None, "readonly is the file's own decision, not a rule's");
    }

    #[test]
    fn a_rule_for_a_key_the_open_configuration_lacks_gives_nothing() {
        // `zoom` belongs to the renderers; 默认 would not know what to do with it.
        let mut settings = crate::settings::Settings::default();
        assert!(settings.set("rule.log.zoom", "2").is_ok());
        assert_eq!(crate::app::startup::rule_values(Some("log"), PLAIN_CONFIG, &settings), None);
    }
}

#[cfg(test)]
#[path = "startup_view_tests.rs"]
mod view_tests;

#[cfg(test)]
mod path_tests {
    use super::path_argument;
    use std::ffi::OsString;
    use std::path::PathBuf;

    fn args(list: &[&str]) -> Vec<OsString> {
        list.iter().map(OsString::from).collect()
    }

    #[test]
    fn a_flag_before_the_file_does_not_hide_the_file() {
        // The CPU shell is reached by a relaunch that puts `--software` first.
        assert_eq!(
            path_argument(args(&["--software", "notes.txt"])),
            Some(PathBuf::from("notes.txt"))
        );
    }

    #[test]
    fn a_path_without_flags_is_the_first_argument() {
        assert_eq!(path_argument(args(&["a.txt"])), Some(PathBuf::from("a.txt")));
    }

    #[test]
    fn a_launch_of_only_flags_opens_nothing() {
        assert_eq!(path_argument(args(&["--software"])), None);
        assert_eq!(path_argument(args(&[])), None);
    }
}
