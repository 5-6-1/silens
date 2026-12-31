//! Typed configuration parameters and the values stored for them.
//!
//! A parameter declares its kind and default together. Tables hold typed values, so a switch
//! cannot silently become text and a number is validated against the declared range before it
//! reaches a renderer.

use std::collections::HashMap;

/// One typed value held for a configuration parameter.
#[derive(Clone, Debug, PartialEq)]
pub enum ParameterValue {
    Switch(bool),
    Number(f32),
    Text(String),
    Choice(&'static str),
}

impl ParameterValue {
    /// Numeric view used by legacy numeric controls. Switches read as 1/0; text and choices do not.
    pub fn as_number(&self) -> Option<f32> {
        match self {
            Self::Switch(value) => Some(if *value { 1.0 } else { 0.0 }),
            Self::Number(value) => Some(*value),
            Self::Text(_) | Self::Choice(_) => None,
        }
    }

    /// Switch view for a two-state parameter.
    pub fn as_switch(&self) -> Option<bool> {
        match self {
            Self::Switch(value) => Some(*value),
            Self::Number(value) => Some(*value != 0.0),
            Self::Text(_) | Self::Choice(_) => None,
        }
    }

    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(value) => Some(value.as_str()),
            Self::Choice(value) => Some(value),
            Self::Switch(_) | Self::Number(_) => None,
        }
    }

    /// Text written into a saved parameter line.
    pub fn saved_text(&self) -> String {
        match self {
            Self::Switch(value) => if *value { "1" } else { "0" }.to_owned(),
            Self::Number(value) => format!("{value}"),
            Self::Text(value) => value.clone(),
            Self::Choice(value) => (*value).to_owned(),
        }
    }
}

impl From<bool> for ParameterValue {
    fn from(value: bool) -> Self {
        Self::Switch(value)
    }
}

impl From<f32> for ParameterValue {
    fn from(value: f32) -> Self {
        Self::Number(value)
    }
}

impl From<String> for ParameterValue {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

/// How a configuration parameter is presented, changed, and validated.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ParameterKind {
    /// A two-state switch.
    Switch,
    /// A bounded numeric knob with an explicit increment and display precision.
    Range { step: f32, decimals: usize },
    /// Free text with a default.
    #[allow(dead_code)]
    Text { default: &'static str },
    /// One of a fixed list of textual options.
    #[allow(dead_code)]
    Choice { options: &'static [&'static str], default: &'static str },
}

/// One adjustable knob of a configuration.
#[derive(Clone, Debug, PartialEq)]
pub struct Parameter {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: ParameterKind,
    pub min: f32,
    pub max: f32,
    pub default: ParameterValue,
}

impl Parameter {
    /// A tick row backed by a boolean value.
    pub const fn switch(key: &'static str, label: &'static str, default: bool) -> Self {
        Self {
            key,
            label,
            kind: ParameterKind::Switch,
            min: 0.0,
            max: 1.0,
            default: ParameterValue::Switch(default),
        }
    }

    /// A numeric knob that steps by whole units.
    pub fn range(key: &'static str, label: &'static str, min: f32, max: f32, default: f32) -> Self {
        Self {
            key,
            label,
            kind: ParameterKind::Range { step: 1.0, decimals: 0 },
            min,
            max,
            default: ParameterValue::Number(default),
        }
    }

    /// A free-text parameter.
    #[allow(dead_code)]
    pub fn text(key: &'static str, label: &'static str, default: &'static str) -> Self {
        Self {
            key,
            label,
            kind: ParameterKind::Text { default },
            min: 0.0,
            max: 0.0,
            default: ParameterValue::Text(default.to_owned()),
        }
    }

    /// A choice between fixed textual options.
    #[allow(dead_code)]
    pub fn choice(
        key: &'static str, label: &'static str, options: &'static [&'static str],
        default: &'static str,
    ) -> Self {
        Self {
            key,
            label,
            kind: ParameterKind::Choice { options, default },
            min: 0.0,
            max: 0.0,
            default: ParameterValue::Choice(default),
        }
    }

    pub fn is_switch(&self) -> bool {
        matches!(self.kind, ParameterKind::Switch)
    }

    /// The numeric default for range/switch controls; other kinds answer `None`.
    pub fn number_default(&self) -> Option<f32> {
        self.default.as_number()
    }

    /// The increment a numeric knob steps by; switches step by one when toggled.
    pub fn step(&self) -> f32 {
        match self.kind {
            ParameterKind::Switch => 1.0,
            ParameterKind::Range { step, .. } => step,
            ParameterKind::Text { .. } | ParameterKind::Choice { .. } => 0.0,
        }
    }

    /// How many decimals the menu should show and keep for this parameter.
    pub fn decimals(&self) -> usize {
        match self.kind {
            ParameterKind::Switch => 0,
            ParameterKind::Range { decimals, .. } => decimals,
            ParameterKind::Text { .. } | ParameterKind::Choice { .. } => 0,
        }
    }

    /// Check and normalize a value against this parameter's declaration.
    ///
    /// Wrong types and non-finite numbers are rejected. Finite numbers are clamped to the declared
    /// range; choices must name one of their options.
    pub fn validate(&self, value: ParameterValue) -> Option<ParameterValue> {
        match (&self.kind, value) {
            (ParameterKind::Switch, ParameterValue::Switch(value)) => {
                Some(ParameterValue::Switch(value))
            }
            (ParameterKind::Range { .. }, ParameterValue::Number(value)) => {
                value.is_finite().then(|| ParameterValue::Number(value.clamp(self.min, self.max)))
            }
            (ParameterKind::Text { .. }, ParameterValue::Text(value)) => {
                Some(ParameterValue::Text(value))
            }
            (ParameterKind::Choice { options, .. }, ParameterValue::Choice(value))
                if options.contains(&value) =>
            {
                Some(ParameterValue::Choice(value))
            }
            _ => None,
        }
    }

    /// Decode a numeric input (a menu step or a `rule.<suffix>.<key>` entry) according to the
    /// declared kind, then validate it. Text and choice parameters never accept a number.
    pub fn decode_number(&self, value: f32) -> Option<ParameterValue> {
        match self.kind {
            ParameterKind::Switch => self.validate(ParameterValue::Switch(value != 0.0)),
            ParameterKind::Range { .. } => self.validate(ParameterValue::Number(value)),
            ParameterKind::Text { .. } | ParameterKind::Choice { .. } => None,
        }
    }

    /// Parse one saved value according to this parameter's declaration.
    pub fn parse_saved(&self, text: &str) -> Option<ParameterValue> {
        let text = text.trim();
        match self.kind {
            ParameterKind::Switch => match text {
                "1" | "true" => Some(ParameterValue::Switch(true)),
                "0" | "false" => Some(ParameterValue::Switch(false)),
                _ => None,
            },
            ParameterKind::Range { .. } => {
                self.validate(ParameterValue::Number(text.parse().ok()?))
            }
            ParameterKind::Text { .. } => Some(ParameterValue::Text(text.to_owned())),
            ParameterKind::Choice { options, .. } => {
                let value = options.iter().copied().find(|option| *option == text)?;
                self.validate(ParameterValue::Choice(value))
            }
        }
    }
}

/// Values for one configuration's parameters. Keys are the declaring parameter names.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParameterValues {
    values: HashMap<&'static str, ParameterValue>,
}

impl ParameterValues {
    pub fn new() -> Self {
        Self::default()
    }

    /// Store a typed value. `'static` keys come from the declaring [`Parameter::key`].
    pub fn insert(
        &mut self, key: &'static str, value: impl Into<ParameterValue>,
    ) -> Option<ParameterValue> {
        self.values.insert(key, value.into())
    }

    pub fn get(&self, key: &str) -> Option<&ParameterValue> {
        self.values.get(key)
    }

    /// Numeric view for renderers and controls that work with numbers.
    pub fn number(&self, key: &str) -> Option<f32> {
        self.values.get(key).and_then(ParameterValue::as_number)
    }

    pub fn switch(&self, key: &str) -> Option<bool> {
        self.values.get(key).and_then(ParameterValue::as_switch)
    }

    pub fn contains_key(&self, key: &str) -> bool {
        self.values.contains_key(key)
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn remove(&mut self, key: &str) -> Option<ParameterValue> {
        self.values.remove(key)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&&'static str, &ParameterValue)> {
        self.values.iter()
    }

    pub fn keys(&self) -> impl Iterator<Item = &&'static str> {
        self.values.keys()
    }
}

impl<'a> IntoIterator for &'a ParameterValues {
    type Item = (&'a &'static str, &'a ParameterValue);
    type IntoIter = std::collections::hash_map::Iter<'a, &'static str, ParameterValue>;

    fn into_iter(self) -> Self::IntoIter {
        self.values.iter()
    }
}

impl FromIterator<(&'static str, ParameterValue)> for ParameterValues {
    fn from_iter<I: IntoIterator<Item = (&'static str, ParameterValue)>>(iter: I) -> Self {
        Self { values: iter.into_iter().collect() }
    }
}

#[cfg(test)]
#[path = "value_tests.rs"]
mod value_tests;
