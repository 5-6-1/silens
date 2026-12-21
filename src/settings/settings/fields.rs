//! The window's own settings as typed declarations.
//!
//! One table says what every built-in field is called in the file, what shape its value has, its
//! range or option list, and whether an untouched default is written out. The typed document
//! reads and writes these rows through this module instead of keeping a second hand-written match
//! beside the settings page. Settings that belong to a configuration (`rule.*`, typography) and
//! session state are dynamic and stay in `typed.rs`.

use super::Settings;
use crate::configure::conf::{self, Setting, SettingValue};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FieldId {
    FontSize,
    Font,
    Wrap,
    AutoLoadLarge,
    Mica,
    TabWidth,
    IndentTabs,
    Theme,
    Lang,
    ThemeName,
    Brightness,
    Renderer,
    FontFile,
    SidebarOpen,
    SidebarWidth,
    Tools,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ChoiceSet {
    Theme,
    Language,
    Renderer,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum FieldKind {
    Switch,
    Number { min: f64, max: f64, step: f64 },
    Choice(ChoiceSet),
    Text,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    Bool(bool),
    Number(f64),
    Text(String),
}

pub(crate) struct Field {
    pub(crate) id: FieldId,
    pub(crate) key: &'static str,
    pub(crate) kind: FieldKind,
    /// False means an untouched default is left out of the file, as the hand-written writer did.
    always: bool,
}

impl Field {
    /// The translated label the settings page shows for this field.
    pub(crate) fn label_key(&self) -> &'static str {
        match self.id {
            FieldId::FontSize => "view-size",
            FieldId::Font => "view-font",
            FieldId::Wrap => "view-wrap",
            FieldId::AutoLoadLarge => "view-large-file",
            FieldId::Mica => "view-mica",
            FieldId::TabWidth => "settings-tab-width",
            FieldId::IndentTabs => "settings-indent-tabs",
            FieldId::Theme => "view-theme",
            FieldId::Lang => "view-language",
            FieldId::ThemeName => "view-theme-name",
            FieldId::Brightness => "view-brightness",
            FieldId::Renderer => "settings-renderer",
            FieldId::FontFile => "view-font-file",
            FieldId::SidebarOpen => "view-sidebar-open",
            FieldId::SidebarWidth => "view-sidebar-width",
            FieldId::Tools => "view-tools",
        }
    }
}
const fn switch(id: FieldId, key: &'static str, always: bool) -> Field {
    Field { id, key, kind: FieldKind::Switch, always }
}

const fn number(
    id: FieldId, key: &'static str, min: f64, max: f64, step: f64, always: bool,
) -> Field {
    Field { id, key, kind: FieldKind::Number { min, max, step }, always }
}

const fn choice_field(id: FieldId, key: &'static str, set: ChoiceSet) -> Field {
    Field { id, key, kind: FieldKind::Choice(set), always: true }
}
const fn text(id: FieldId, key: &'static str) -> Field {
    Field { id, key, kind: FieldKind::Text, always: false }
}

/// The declaration order is also the order the window fields are written in.
pub(crate) const ALL: &[Field] = &[
    number(FieldId::FontSize, "font_size", 6.0, 96.0, 1.0, true),
    number(FieldId::Font, "font", 0.0, 3.0, 1.0, false),
    switch(FieldId::Wrap, "wrap", true),
    switch(FieldId::AutoLoadLarge, "auto_load_large", true),
    switch(FieldId::Mica, "mica", false),
    number(FieldId::TabWidth, "tab_width", 1.0, 16.0, 1.0, false),
    switch(FieldId::IndentTabs, "indent_tabs", false),
    choice_field(FieldId::Theme, "theme", ChoiceSet::Theme),
    choice_field(FieldId::Lang, "lang", ChoiceSet::Language),
    text(FieldId::ThemeName, "theme_name"),
    number(FieldId::Brightness, "brightness", -20.0, 20.0, 1.0, false),
    choice_field(FieldId::Renderer, "renderer", ChoiceSet::Renderer),
    text(FieldId::FontFile, "font_file"),
    switch(FieldId::SidebarOpen, "sidebar_open", true),
    number(FieldId::SidebarWidth, "sidebar_width", 140.0, 480.0, 1.0, true),
    text(FieldId::Tools, "tools"),
];

/// The row for a built-in key, or `None` for a field owned by a configuration or session.
pub(crate) fn find(key: &str) -> Option<&'static Field> {
    ALL.iter().find(|field| field.key == key)
}

pub(crate) fn options(set: ChoiceSet) -> Vec<String> {
    match set {
        ChoiceSet::Theme => ["system", "light", "dark"].map(str::to_owned).to_vec(),
        ChoiceSet::Language => {
            let mut out = vec!["auto".to_owned()];
            out.extend(crate::i18n::ALL.iter().map(|locale| locale.code().to_owned()));
            out
        }
        ChoiceSet::Renderer => ["auto", "glow", "wgpu", "software"].map(str::to_owned).to_vec(),
    }
}

pub(crate) fn read(field: &Field, settings: &Settings) -> Value {
    match field.id {
        FieldId::FontSize => Value::Number(f64::from(settings.font_size)),
        FieldId::Font => Value::Number(f64::from(settings.font)),
        FieldId::Wrap => Value::Bool(settings.wrap),
        FieldId::AutoLoadLarge => Value::Bool(settings.auto_load_large),
        FieldId::Mica => Value::Bool(settings.mica),
        FieldId::TabWidth => Value::Number(f64::from(settings.tab_width)),
        FieldId::IndentTabs => Value::Bool(settings.indent_tabs),
        FieldId::Theme => Value::Text(settings.theme.clone()),
        FieldId::Lang => Value::Text(settings.lang.clone()),
        FieldId::ThemeName => Value::Text(settings.theme_name.clone().unwrap_or_default()),
        FieldId::Brightness => Value::Number(f64::from(settings.brightness)),
        FieldId::Renderer => Value::Text(settings.renderer.clone()),
        FieldId::FontFile => Value::Text(settings.font_file.clone().unwrap_or_default()),
        FieldId::SidebarOpen => Value::Bool(settings.sidebar_open),
        FieldId::SidebarWidth => Value::Number(f64::from(settings.sidebar_width)),
        FieldId::Tools => Value::Text(settings.tools.join(", ")),
    }
}

fn shape(setting: &Setting) -> bool {
    match &setting.value {
        SettingValue::Bool(_) | SettingValue::Number(_) | SettingValue::Text(_) => true,
        SettingValue::Choice(options) => setting.now.is_some() || !options.is_empty(),
        SettingValue::Keys(_) => false,
    }
}

/// Whether a document setting has the shape this built-in field promises.
pub(crate) fn accepts(field: &Field, setting: &Setting) -> bool {
    if !shape(setting) {
        return false;
    }
    match field.kind {
        FieldKind::Switch => matches!(setting.value, SettingValue::Bool(_)),
        FieldKind::Number { .. } => matches!(setting.value, SettingValue::Number(_)),
        FieldKind::Choice(_) => {
            matches!(setting.value, SettingValue::Text(_) | SettingValue::Choice(_))
        }
        FieldKind::Text => matches!(setting.value, SettingValue::Text(_)),
    }
}

/// Turn an accepted document setting into the value type used by the page and the file writer.
pub(crate) fn from_setting(field: &Field, setting: &Setting) -> Option<Value> {
    if !accepts(field, setting) {
        return None;
    }
    Some(match (&field.kind, &setting.value) {
        (FieldKind::Switch, SettingValue::Bool(value)) => Value::Bool(*value),
        (FieldKind::Number { .. }, SettingValue::Number(value)) => Value::Number(*value),
        (FieldKind::Text, SettingValue::Text(value)) => Value::Text(value.clone()),
        (FieldKind::Choice(_), SettingValue::Text(value)) => Value::Text(value.clone()),
        (FieldKind::Choice(_), SettingValue::Choice(options)) => {
            Value::Text(setting.now.clone().or_else(|| options.first().cloned())?)
        }
        _ => return None,
    })
}

/// Write one value with the normalising each field has always applied when read from a file.
pub(crate) fn write(field: &Field, settings: &mut Settings, value: Value) -> bool {
    let value = match (field.kind, value) {
        (FieldKind::Number { min, max, .. }, Value::Number(value)) => {
            Value::Number(value.clamp(min, max))
        }
        (_, value) => value,
    };
    match (field.id, value) {
        (FieldId::FontSize, Value::Number(value)) => settings.font_size = value as f32,
        (FieldId::Font, Value::Number(value)) => settings.font = (value as u8).min(3),
        (FieldId::Wrap, Value::Bool(value)) => settings.wrap = value,
        (FieldId::AutoLoadLarge, Value::Bool(value)) => settings.auto_load_large = value,
        (FieldId::Mica, Value::Bool(value)) => settings.mica = value,
        (FieldId::TabWidth, Value::Number(value)) => {
            settings.tab_width = (value as u8).clamp(1, 16)
        }
        (FieldId::IndentTabs, Value::Bool(value)) => settings.indent_tabs = value,
        (FieldId::Theme, Value::Text(value)) => settings.theme = value,
        (FieldId::Lang, Value::Text(value)) => settings.lang = value,
        (FieldId::ThemeName, Value::Text(value)) => {
            settings.theme_name = (!value.is_empty()).then_some(value);
        }
        (FieldId::Brightness, Value::Number(value)) => settings.brightness = value as i32,
        (FieldId::Renderer, Value::Text(value)) => settings.renderer = value,
        (FieldId::FontFile, Value::Text(value)) => {
            settings.font_file = (!value.is_empty()).then_some(value);
        }
        (FieldId::SidebarOpen, Value::Bool(value)) => settings.sidebar_open = value,
        (FieldId::SidebarWidth, Value::Number(value)) => settings.sidebar_width = value as f32,
        (FieldId::Tools, Value::Text(value)) => {
            settings.tools = crate::settings::tool_names(&value)
        }
        _ => return false,
    }
    true
}

/// A built-in field's value in the plain text the command channel uses.
pub(crate) fn get_text(field: &Field, settings: &Settings) -> Option<String> {
    let value = match read(field, settings) {
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => match field.id {
            FieldId::FontSize | FieldId::SidebarWidth => (value as f32).to_string(),
            _ => (value as i64).to_string(),
        },
        Value::Text(value) => {
            if matches!(field.id, FieldId::ThemeName | FieldId::FontFile) && value.is_empty() {
                return None;
            }
            value
        }
    };
    Some(value)
}

/// Set a built-in field from command text, keeping the refusals callers already depend on.
pub(crate) fn set_text(field: &Field, settings: &mut Settings, text: &str) -> Result<(), ()> {
    let value = text.trim();
    let value = match field.kind {
        FieldKind::Switch => {
            let on = if matches!(field.id, FieldId::Wrap | FieldId::SidebarOpen) {
                value == "true"
            } else {
                value != "false"
            };
            Value::Bool(on)
        }
        FieldKind::Number { min, max, .. } => {
            let number = match field.id {
                FieldId::FontSize => value
                    .parse::<f32>()
                    .ok()
                    .filter(|size| (6.0..=96.0).contains(size))
                    .map(f64::from),
                FieldId::Font => value.parse::<u8>().ok().filter(|code| *code <= 3).map(f64::from),
                FieldId::TabWidth => {
                    value.parse::<u8>().ok().map(|width| f64::from(width.clamp(1, 16)))
                }
                FieldId::Brightness => value
                    .parse::<i32>()
                    .ok()
                    .filter(|offset| (-20..=20).contains(offset))
                    .map(f64::from),
                FieldId::SidebarWidth => value.parse::<f32>().ok().map(f64::from),
                _ => value.parse::<f64>().ok(),
            }
            .ok_or(())?;
            Value::Number(number.clamp(min, max))
        }
        FieldKind::Choice(set) => {
            let valid = match set {
                ChoiceSet::Theme => true,
                ChoiceSet::Language => {
                    value.is_empty() || value == "auto" || {
                        crate::i18n::Locale::from_code(value).is_some()
                    }
                }
                ChoiceSet::Renderer => matches!(value, "auto" | "glow" | "wgpu" | "software"),
            };
            if !valid {
                return Err(());
            }
            Value::Text(value.to_owned())
        }
        FieldKind::Text => Value::Text(value.to_owned()),
    };
    if write(field, settings, value) { Ok(()) } else { Err(()) }
}

fn choice(out: &mut String, key: &str, fixed: Vec<String>, current: &str) {
    let mut options = fixed;
    if !options.iter().any(|option| option == current) {
        options.push(current.to_owned());
    }
    let list: Vec<String> = options.iter().map(|option| conf::quote(option)).collect();
    out.push_str(&format!("{key} = [{}]\n{key}.now = {}\n", list.join(", "), conf::quote(current)));
}

/// Append one field's line, or nothing when it holds an omitted default.
pub(crate) fn write_line(field: &Field, settings: &Settings, out: &mut String) {
    let value = read(field, settings);
    if !field.always {
        let default = read(field, &Settings::default());
        let untouched = matches!((&value, &default), (Value::Bool(a), Value::Bool(b)) if a == b)
            || matches!((&value, &default), (Value::Number(a), Value::Number(b)) if a == b)
            || matches!((&value, &default), (Value::Text(a), Value::Text(b)) if a == b);
        if untouched {
            return;
        }
    }
    let key = field.key;
    match (&field.kind, value) {
        (FieldKind::Switch, Value::Bool(value)) => {
            out.push_str(&format!("{key} = {value}\n"));
        }
        (FieldKind::Number { .. }, Value::Number(value)) => match field.id {
            FieldId::FontSize | FieldId::SidebarWidth => {
                out.push_str(&format!("{key} = {}\n", conf::number_literal(value)));
            }
            _ => out.push_str(&format!("{key} = {}\n", value as i64)),
        },
        (FieldKind::Choice(set), Value::Text(current)) => {
            choice(out, key, options(*set), &current);
        }
        (FieldKind::Text, Value::Text(value)) => {
            out.push_str(&format!("{key} = {}\n", conf::quote(&value)));
        }
        _ => {}
    }
}
