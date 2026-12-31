//! Reading and writing configuration parameters for live tabs.

use crate::*;

use crate::configure::{self, configure};
use crate::settings::KeyMode;

impl App {
    /// One parameter of the active tab: the suffix's own rule first, then the instance's own
    /// table, then the configuration's template.
    pub(crate) fn active_value(&self, key: &str) -> Option<f32> {
        if key == "readonly" {
            let state = self.state.get(self.active)?;
            if state.file.forced_read_only != ForcedReadOnly::None {
                return Some(1.0);
            }
            return Some(if state.file.readonly.unwrap_or(false) { 1.0 } else { 0.0 });
        }
        if key == configure::HELIX_PARAMETER.key {
            return Some(if self.settings.key_mode == KeyMode::Helix { 1.0 } else { 0.0 });
        }
        if let Some(state) = self.state.get(self.active) {
            if let Some(value) = state.file.values.as_ref().and_then(|values| values.number(key)) {
                return Some(value);
            }
            let config = self.resolved_config_for(self.active);
            if let Some(value) =
                state.file.parameters.get(&config).and_then(|values| values.number(key))
            {
                return Some(value);
            }
            if let Some(value) =
                state.instance.as_ref().and_then(|instance| instance.values.number(key))
            {
                return Some(value);
            }
        }
        self.config_values.get(self.resolved_config()).and_then(|values| values.number(key))
    }

    /// All parameters in effect for one tab: its instance table with the suffix's own rule on top.
    pub(crate) fn effective_parameters(&self, index: usize) -> configure::ParameterValues {
        let config = self.resolved_config_for(index);
        let mut values = self
            .state
            .get(index)
            .and_then(|state| state.file.parameters.get(&config).cloned())
            .or_else(|| {
                self.state
                    .get(index)
                    .and_then(|state| state.instance.as_ref())
                    .map(|instance| instance.values.clone())
            })
            .or_else(|| self.config_values.get(config).cloned())
            .unwrap_or_default();
        if let Some(rule) = self.state.get(index).and_then(|state| state.file.values.as_ref()) {
            for (key, value) in rule {
                values.insert(key, value.clone());
            }
        }
        values
    }

    /// Write a parameter for the active tab: a tab carrying its own rule keeps the change there,
    /// so the rule still describes the suffix on the next launch. Otherwise the change goes to
    /// the instance and to the template for future instances; sibling instances stay untouched.
    pub(crate) fn set_parameter(&mut self, key: &'static str, value: f32) {
        if key == "readonly" {
            self.set_readonly_parameter(value >= 0.5);
            return;
        }
        if key == configure::HELIX_PARAMETER.key {
            self.settings.key_mode = if value >= 0.5 { KeyMode::Helix } else { KeyMode::Normal };
            return;
        }
        let index = self.resolved_config();
        let Some(parameter) =
            configure(index).parameters().into_iter().find(|parameter| parameter.key == key)
        else {
            return;
        };
        let Some(typed) = parameter.decode_number(value) else {
            return;
        };
        if let Some(state) = self.state.get_mut(self.active) {
            if let Some(values) = state.file.values.as_mut()
                && values.contains_key(key)
            {
                values.insert(key, typed);
                return;
            }
            if let Some(instance) = state.instance.as_mut() {
                instance.values.insert(key, typed.clone());
            }
            state.file.parameters.entry(index).or_default().insert(key, typed.clone());
        }
        if let Some(values) = self.config_values.get_mut(index) {
            values.insert(key, typed);
        }
    }

    /// Drop a saved override from the template and from every live instance of the active
    /// configuration, so a window-wide choice immediately outranks it everywhere.
    pub(crate) fn drop_parameter_override(&mut self, key: &str) {
        let index = self.resolved_config();
        if let Some(values) = self.config_values.get_mut(index) {
            values.remove(key);
        }
        for state in &mut self.state {
            if let Some(values) = state.file.parameters.get_mut(&index) {
                values.remove(key);
            }
            if let Some(instance) = state.instance.as_mut()
                && (instance.config == index || instance.failed_config == Some(index))
            {
                instance.values.remove(key);
            }
        }
    }
}
