//! Startup: the entry point, the panic log, the window size, and the mapping from
//! a suffix to a configuration.

use crate::*;

/// Record a panic before the process aborts, so a crash leaves evidence instead
/// of an empty window.
pub(crate) fn install_panic_log() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let path = std::env::temp_dir().join("just-open-panic.log");
        let backtrace = std::backtrace::Backtrace::force_capture();
        let message = format!("{info}\n\n{backtrace}\n");
        let _ = std::fs::write(&path, message);
        previous(info);
    }));
}

/// Opening window size in points. `JUST_OPEN_SIZE=760x520` overrides the default,
/// which matters on a screen too small for 1100x720 at the current scaling.
pub(crate) fn startup_size() -> [f32; 2] {
    // An explicit size wins: it is what a script or a screenshot run means to say.
    if let Some(spec) = std::env::var_os("JUST_OPEN_SIZE") {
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
        Some((width, height)) => [width, height],
        None => {
            [crate::app::view::window_size::DEFAULT.0, crate::app::view::window_size::DEFAULT.1]
        }
    }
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
/// is 150 MB" is about what can be held in memory at all. A per-suffix choice of 默认 made
/// every later big file of that kind open editable, which is the one thing the read-only
/// configuration exists to prevent.
pub(crate) fn resolve_config(
    suffix: Option<&str>, size: u64, stored: &std::collections::BTreeMap<String, String>,
) -> usize {
    if size >= crate::READ_ONLY_BYTES {
        return crate::configure::READ_ONLY_CONFIG;
    }
    if let Some(suffix) = suffix
        && let Some(name) = stored.get(suffix)
        && let Some(index) = crate::configure::by_name(name)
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
                .filter(|parameter| !crate::configure::typography_keys().contains(&parameter.key))
                .map(|parameter| (parameter.key, parameter.default))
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
        configure::typography::apply_saved(saved, values, &configure.parameters());
    }
}

/// Where the user's suffix mappings live: beside `settings.conf`.
pub(crate) fn mappings_path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("APPDATA").map(std::path::PathBuf::from).or_else(|| {
        std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".config"))
    })?;
    Some(base.join("just-open").join("mappings.conf"))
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

/// Apply the mappings' parameter values, so a mapped suffix opens with its own typography.
pub(crate) fn apply_mapping_values(
    values: &mut [configure::ParameterValues], mappings: &configure::Mappings,
) {
    for mapping in mappings.iter() {
        let Some(target) = values.get_mut(mapping.engine) else {
            continue;
        };
        for (key, value) in &mapping.values {
            target.insert(key, *value);
        }
    }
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
    let declared = CONFIGURES[config].parameters();
    let mut values = configure::ParameterValues::default();
    for (key, value) in rules {
        if let Some(parameter) = declared.iter().find(|parameter| parameter.key == key) {
            values.insert(parameter.key, *value);
        }
    }
    (!values.is_empty()).then_some(values)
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
    use crate::configure::{CONFIGURES, PLAIN_CONFIG, READ_ONLY_CONFIG};
    use std::collections::BTreeMap;

    fn stored(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
    }

    #[test]
    fn a_file_at_the_threshold_opens_read_only() {
        let empty = stored(&[]);
        assert_eq!(resolve_config(Some("md"), crate::READ_ONLY_BYTES, &empty), READ_ONLY_CONFIG);
        assert_eq!(
            resolve_config(Some("log"), crate::READ_ONLY_BYTES + 1, &empty),
            READ_ONLY_CONFIG
        );
        // One byte below and the suffix decides, as it always did.
        assert_ne!(
            resolve_config(Some("md"), crate::READ_ONLY_BYTES - 1, &empty),
            READ_ONLY_CONFIG
        );
    }

    #[test]
    fn size_wins_over_a_configuration_the_reader_picked_by_hand() {
        // Picking 默认 for `.md` must not make the *next* 150 MB `.md` open editable: the
        // stored choice is about a kind of file, the size is about what fits in memory.
        let chosen = stored(&[("md", "默认"), ("txt", "Markdown")]);
        assert_eq!(
            resolve_config(Some("md"), crate::READ_ONLY_BYTES * 2, &chosen),
            READ_ONLY_CONFIG
        );
        assert_eq!(
            resolve_config(Some("txt"), crate::READ_ONLY_BYTES + 9, &chosen),
            READ_ONLY_CONFIG
        );
        // Under the threshold the stored choice still applies.
        let index = resolve_config(Some("txt"), crate::READ_ONLY_BYTES - 1, &chosen);
        assert_eq!(CONFIGURES[index].name(), "Markdown");
    }

    #[test]
    fn only_the_read_only_configuration_refuses_input() {
        let refusing: Vec<&str> = CONFIGURES
            .iter()
            .filter(|config| config.read_only())
            .map(|config| config.name())
            .collect();
        assert_eq!(refusing, vec!["只读"]);
        assert_eq!(CONFIGURES[PLAIN_CONFIG].name(), "默认");
    }

    #[test]
    fn every_configuration_carries_the_view_settings_it_needs() {
        // Size, family and wrapping are the window's, so no configuration's defaults may carry
        // them: a table that did would outrank `[window]`, which is how one number used to live in
        // three places. A renderer typesets nothing, so its one control is a zoom; a text page
        // needs no default of its own.
        for (index, values) in crate::app::startup::config_defaults().iter().enumerate() {
            let name = CONFIGURES[index].name();
            assert!(!values.contains_key("size"), "{name} still carries a size");
            assert!(!values.contains_key("font"), "{name} still carries a family");
            assert!(!values.contains_key("wrap"), "{name} still carries a wrap");
            assert!(
                values.is_empty() || values.contains_key("zoom"),
                "{name} carries something no window property covers: {values:?}"
            );
        }
    }

    #[test]
    fn a_rule_gives_its_own_suffix_values_and_nobody_else_ones() {
        // `.log` opens as 默认; the rule adds a size for that kind of file only. The configuration
        // table itself is untouched, which is the whole point: the next `.txt` stays as it was.
        let mut settings = crate::settings::Settings::default();
        assert!(settings.set("rule.log.size", "16").is_ok());
        let values = crate::app::startup::rule_values(Some("log"), PLAIN_CONFIG, &settings)
            .expect("the rule names a parameter 默认 declares");
        assert_eq!(values.get("size"), Some(&16.0));
        assert_eq!(
            crate::app::startup::rule_values(Some("txt"), PLAIN_CONFIG, &settings),
            None,
            "a suffix with no rule carries nothing"
        );
    }

    #[test]
    fn a_rule_only_carries_parameters_the_configuration_declares() {
        let mut settings = crate::settings::Settings::default();
        assert!(settings.set("rule.png.zoom", "2").is_ok());
        assert!(settings.set("rule.png.nonsense", "3").is_ok());
        let image = CONFIGURES.iter().position(|config| config.name() == "图片").expect("图片");
        let values = crate::app::startup::rule_values(Some("png"), image, &settings)
            .expect("zoom is declared by 图片");
        assert_eq!(values.get("zoom"), Some(&2.0));
        assert!(!values.contains_key("nonsense"));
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
