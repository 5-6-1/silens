//! Configuration-owned parameters that the settings page shows after the window fields.

use crate::configure::{CONFIGURES, Parameter};
use crate::*;

/// Every configuration with parameters beyond the window typography, in registry order.
pub(crate) fn extra_parameters() -> Vec<(usize, Vec<Parameter>)> {
    CONFIGURES
        .iter()
        .enumerate()
        .filter_map(|(index, configure)| {
            let parameters: Vec<Parameter> = configure
                .parameters()
                .into_iter()
                .filter(|parameter| !crate::configure::typography_keys().contains(&parameter.key))
                .collect();
            (!parameters.is_empty()).then_some((index, parameters))
        })
        .collect()
}

fn value_of(app: &App, index: usize, parameter: &Parameter) -> f32 {
    app.config_values
        .get(index)
        .and_then(|values| values.get(parameter.key).copied())
        .unwrap_or(parameter.default)
}

/// Draw one configuration's section. A changed value is saved at once.
pub(crate) fn rows(app: &mut App, ui: &mut egui::Ui) {
    for (index, parameters) in extra_parameters() {
        let mut titled = false;
        for parameter in parameters {
            let label = i18n::t(parameter.label);
            if !titled {
                ui.add_space(8.0);
                ui.strong(crate::configure::display_name(CONFIGURES[index].name()));
                titled = true;
            }
            let mut value = value_of(app, index, &parameter);
            let changed = if (parameter.max - parameter.min) <= 1.0 {
                let mut on = value >= 0.5;
                let _response = ui.checkbox(&mut on, &label);
                if on != (value >= 0.5) {
                    value = if on { 1.0 } else { 0.0 };
                    true
                } else {
                    false
                }
            } else {
                let mut number = f64::from(value);
                let changed = super::settings_controls::settings_number::parameter_control(
                    ui,
                    index,
                    parameter.key,
                    &label,
                    &mut number,
                    (f64::from(parameter.min), f64::from(parameter.max), 1.0),
                    false,
                );
                if changed {
                    value = number as f32;
                }
                changed
            };
            if changed {
                if let Some(values) = app.config_values.get_mut(index) {
                    values.insert(parameter.key, value);
                }
                app.typography_changed = true;
                app.render = None;
            }
        }
    }
}

#[cfg(test)]
#[path = "settings_config_tests.rs"]
mod tests;
