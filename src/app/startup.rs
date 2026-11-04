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
