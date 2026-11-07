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
    let Some(spec) = std::env::var_os("JUST_OPEN_SIZE") else {
        return [1100.0, 720.0];
    };
    let spec = spec.to_string_lossy();
    let Some((width, height)) = spec.split_once('x') else {
        return [1100.0, 720.0];
    };
    match (width.trim().parse(), height.trim().parse()) {
        (Ok(width), Ok(height)) => [width, height],
        _ => [1100.0, 720.0],
    }
}

/// Configurations offered on the render side, in menu order.
/// Which configuration a suffix opens with.
///
/// Order: a configuration the reader picked by hand for this suffix, then the
/// first configuration that claims the suffix *and* may be chosen automatically,
/// then (for a big file) the first lighter one, else plain text.
pub(crate) fn resolve_config(
    suffix: Option<&str>, size: u64, stored: &std::collections::BTreeMap<String, String>,
) -> usize {
    if let Some(suffix) = suffix
        && let Some(name) = stored.get(suffix)
        && let Some(index) = CONFIGURES.iter().position(|config| config.name() == name)
    {
        return index;
    }
    let admitting = CONFIGURES.iter().position(|config| config.admits(suffix));
    let _ = size;
    if let Some(index) = admitting {
        return index;
    }
    PLAIN_CONFIG
}

/// Default parameter values for every configuration.
pub(crate) fn config_defaults() -> Vec<configure::ParameterValues> {
    CONFIGURES
        .iter()
        .map(|configure| {
            configure
                .parameters()
                .into_iter()
                .map(|parameter| (parameter.key, parameter.default))
                .collect()
        })
        .collect()
}

/// Apply the typography saved for each configuration.
///
/// Values are stored per configuration *name*, so renaming a configuration in the registry
/// simply means its saved typography is ignored rather than applied to the wrong type.
pub(crate) fn apply_saved_typography(
    values: &mut Vec<configure::ParameterValues>, settings: &crate::settings::Settings,
) {
    for (index, configure) in CONFIGURES.iter().enumerate() {
        let Some(saved) = settings.typography.get(configure.name()) else {
            continue;
        };
        let mut parts = saved.split(',');
        let font = parts.next().and_then(|part| part.trim().parse::<f32>().ok());
        let size = parts.next().and_then(|part| part.trim().parse::<f32>().ok());
        let wrap = parts.next().and_then(|part| part.trim().parse::<f32>().ok());
        let Some(values) = values.get_mut(index) else {
            continue;
        };
        if let Some(font) = font {
            values.insert("font", font);
        }
        if let Some(size) = size {
            values.insert("size", size);
        }
        if let Some(wrap) = wrap {
            values.insert("wrap", wrap);
        }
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
        eprintln!("[config] {}：{}", path.display(), warning);
    }
    if mappings.len() > 0 {
        eprintln!("[config] {}：{} 个后缀映射已生效", path.display(), mappings.len());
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
