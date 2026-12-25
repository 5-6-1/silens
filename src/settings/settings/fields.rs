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
    ThemeName,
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
    label_key: &'static str,
    group: u8,
    view: bool,
    pub(crate) whole: bool,
    pub(crate) unit: Option<&'static str>,
    pub(crate) placeholder_key: Option<&'static str>,
    pub(crate) pick: Option<conf::Pick>,
    pub(crate) filter_key: Option<&'static str>,
}

#[path = "fields_write.rs"]
mod fields_write;
pub(crate) use fields_write::{write_hints, write_line};
#[path = "fields_text.rs"]
mod fields_text;
pub(crate) use fields_text::{get_text, set_text};

impl Field {
    pub(crate) fn label_key(&self) -> &'static str {
        self.label_key
    }
    pub(crate) fn placeholder_key(&self) -> Option<&'static str> {
        self.placeholder_key
    }
    pub(crate) fn pick(&self) -> Option<conf::Pick> {
        self.pick
    }
    pub(crate) fn filter_key(&self) -> Option<&'static str> {
        self.filter_key
    }
    /// A persistent preference whose absence must not silently bring a default back.
    /// Empty text inputs and overrides of the action defaults are optional by design.
    pub(crate) fn required(&self) -> bool {
        !self.view && self.always && !matches!(self.id, FieldId::FontFile | FieldId::Tools)
    }
    pub(crate) fn unit(&self) -> Option<&'static str> {
        self.unit
    }
    const fn named(mut self, label_key: &'static str) -> Self {
        self.label_key = label_key;
        self
    }
    const fn in_group(mut self, group: u8) -> Self {
        self.group = group;
        self
    }
    const fn view(mut self) -> Self {
        self.view = true;
        self
    }
    const fn optional(mut self) -> Self {
        self.always = false;
        self
    }
    const fn whole(mut self, whole: bool) -> Self {
        self.whole = whole;
        self
    }
    const fn px(mut self, unit: &'static str) -> Self {
        self.unit = Some(unit);
        self
    }
    const fn with_pick(mut self, pick: conf::Pick) -> Self {
        self.pick = Some(pick);
        self
    }
    const fn placeholder(mut self, key: &'static str) -> Self {
        self.placeholder_key = Some(key);
        self
    }
    const fn filter(mut self, key: &'static str) -> Self {
        self.filter_key = Some(key);
        self
    }
}
const fn switch(id: FieldId, key: &'static str, always: bool) -> Field {
    base(id, key, FieldKind::Switch, always)
}

const fn number(
    id: FieldId, key: &'static str, min: f64, max: f64, step: f64, always: bool,
) -> Field {
    base(id, key, FieldKind::Number { min, max, step }, always)
}

const fn choice_field(id: FieldId, key: &'static str, set: ChoiceSet) -> Field {
    base(id, key, FieldKind::Choice(set), true)
}
const fn text_always(id: FieldId, key: &'static str) -> Field {
    base(id, key, FieldKind::Text, true)
}
const fn base(id: FieldId, key: &'static str, kind: FieldKind, always: bool) -> Field {
    Field {
        id,
        key,
        kind,
        always,
        label_key: "",
        group: 0,
        view: false,
        whole: true,
        unit: None,
        placeholder_key: None,
        pick: None,
        filter_key: None,
    }
}

/// The declaration order is also the order the window fields are written in.
pub(crate) const ALL: &[Field] = &[
    number(FieldId::FontSize, "font_size", 6.0, 96.0, 1.0, true)
        .named("view-size")
        .in_group(0)
        .view()
        .whole(false)
        .px("px"),
    number(FieldId::Font, "font", 0.0, 3.0, 1.0, false).named("view-font").in_group(0).view(),
    switch(FieldId::Wrap, "wrap", true).named("view-wrap").in_group(1).view(),
    switch(FieldId::AutoLoadLarge, "auto_load_large", true).named("view-large-file").in_group(1),
    switch(FieldId::Mica, "mica", true).named("view-mica").in_group(0),
    number(FieldId::TabWidth, "tab_width", 1.0, 16.0, 1.0, true)
        .named("settings-tab-width")
        .in_group(1),
    switch(FieldId::IndentTabs, "indent_tabs", true).named("settings-indent-tabs").in_group(1),
    choice_field(FieldId::Theme, "theme", ChoiceSet::Theme).named("view-theme").in_group(0).view(),
    choice_field(FieldId::Lang, "lang", ChoiceSet::Language)
        .named("view-language")
        .in_group(2)
        .view(),
    choice_field(FieldId::ThemeName, "theme_name", ChoiceSet::ThemeName)
        .named("view-theme-name")
        .in_group(0)
        .view()
        .optional(),
    number(FieldId::Brightness, "brightness", -20.0, 20.0, 1.0, false)
        .named("view-brightness")
        .in_group(0)
        .view(),
    choice_field(FieldId::Renderer, "renderer", ChoiceSet::Renderer)
        .named("settings-renderer")
        .in_group(0),
    text_always(FieldId::FontFile, "font_file")
        .named("view-font-file")
        .in_group(0)
        .view()
        .placeholder("settings-font-file-hint")
        .with_pick(conf::Pick::File)
        .filter("settings-font-file-filter"),
    switch(FieldId::SidebarOpen, "sidebar_open", true)
        .named("view-sidebar-open")
        .in_group(2)
        .view(),
    number(FieldId::SidebarWidth, "sidebar_width", 140.0, 480.0, 1.0, true)
        .named("view-sidebar-width")
        .in_group(2)
        .whole(false)
        .px("px"),
    text_always(FieldId::Tools, "tools").named("view-tools").in_group(1),
];

/// The order in which settings are written and shown.
pub(crate) const GROUPS: [&str; 4] = [
    "settings-group-appearance",
    "settings-group-editor",
    "settings-group-window",
    "settings-group-keys",
];

/// Fields the 视图 menu applies and remembers at once. They live in `view.conf`, not in the
/// settings draft: changing how the page is read should not have to wait for a Save, nor
/// overwrite the settings text someone is still editing.
pub(crate) fn immediate(id: FieldId) -> bool {
    ALL.iter().find(|field| field.id == id).is_some_and(|field| field.view)
}

/// The group one declared field belongs to. The writer and the page both read this table.
pub(crate) fn group_of(id: FieldId) -> &'static str {
    let field = ALL.iter().find(|field| field.id == id).expect("every FieldId is declared");
    GROUPS[usize::from(field.group)]
}

/// The row for a built-in key, or `None` for a field owned by a configuration or session.
pub(crate) fn find(key: &str) -> Option<&'static Field> {
    ALL.iter().find(|field| field.key == key)
}

pub(crate) fn options(set: ChoiceSet) -> Vec<String> {
    match set {
        ChoiceSet::Theme => ["system", "light", "dark"].map(str::to_owned).to_vec(),
        ChoiceSet::ThemeName => {
            let mut out = vec![String::new()];
            out.extend(crate::theme::pack_names());
            out
        }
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
