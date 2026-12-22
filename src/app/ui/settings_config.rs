//! Configuration-owned parameters that the settings page shows after the window fields.

use super::settings_search::Hit;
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

/// Draw one configuration's section, if the search reaches any of its rows. Returns whether
/// a value changed and was saved.
pub(crate) fn rows(
    app: &mut App, ui: &mut egui::Ui, hit: &dyn Fn(&str) -> bool, target: Option<Hit>,
) {
    for (index, parameters) in extra_parameters() {
        let mut titled = false;
        for parameter in parameters {
            let label = i18n::t(parameter.label);
            if !hit(parameter.key) && !hit(&label) {
                continue;
            }
            if !titled {
                ui.add_space(8.0);
                ui.strong(crate::configure::display_name(CONFIGURES[index].name()));
                titled = true;
            }
            let focus = target == Some(Hit::Parameter(index, parameter.key));
            let mut value = value_of(app, index, &parameter);
            let changed = if (parameter.max - parameter.min) <= 1.0 {
                let mut on = value >= 0.5;
                let response = ui.checkbox(&mut on, &label);
                if focus {
                    response.request_focus();
                }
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
                    focus,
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
