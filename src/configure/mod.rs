//! Configurations: the traits a renderer implements, and the registry that lists them.

pub(crate) mod centred;
// Some editing helpers are for the settings page, which is being wired to this model now.
#[allow(dead_code)]
pub(crate) mod conf;
mod csv;
pub(crate) mod csv_cells;
mod edit;
mod grammars;
pub(crate) mod hex;
pub(crate) mod hex_select;
mod host;
mod image;
pub(crate) mod image_size;
mod json;
mod mappings;
pub(crate) mod markdown;
mod markdown_outline;
mod markdown_outline_panel;
pub(crate) use markdown_outline_panel::{
    OutlineDrag, OutlineRow, outline_divider, outline_list, page_columns,
};
mod overlay;
pub(crate) mod plain;
pub(crate) mod scroll_rail;
pub(crate) mod settings_config;
mod svg;
mod text;
pub(crate) mod zoom_row;

pub(crate) use csv::CsvConfigure;
pub(crate) use edit::Configure;

pub(crate) use hex::HexConfigure;
pub(crate) use host::{Frame, Host, TabRef};
pub(crate) use image::ImageConfigure;
pub(crate) use json::JsonConfigure;
pub(crate) use mappings::Mappings;
pub(crate) use markdown::MarkdownConfigure;
// Phase 3 puts a layer on top of a page with this; today the cards draw their own areas.
#[allow(unused_imports)]
pub(crate) use overlay::OverlayScope;
pub(crate) use settings_config::SettingsConfigure;
pub(crate) use svg::SvgConfigure;
pub(crate) use text::{DefaultConfigure, ReadOnlyConfigure, syntax_hint};

/// Ordinary configurations, in match order: the first admitting a suffix wins.
/// The settings form is deliberately absent: it is not a format handler.
pub(crate) static CONFIGURES: [&dyn Configure; 8] = [
    &MarkdownConfigure,
    &CsvConfigure,
    &JsonConfigure,
    &SvgConfigure,
    &ImageConfigure,
    &ReadOnlyConfigure,
    &DefaultConfigure,
    &HexConfigure,
];

/// Index of the fallback in [`CONFIGURES`], and of the read-only one a large file opens with.
pub(crate) const PLAIN_CONFIG: usize = 6;
pub(crate) const READ_ONLY_CONFIG: usize = 5;
/// The slot after all ordinary formats, occupied only by the settings file itself.
pub(crate) const SETTINGS_CONFIG: usize = CONFIGURES.len();

/// The handler behind a resolved index, including the separate settings slot.
pub(crate) fn configure(index: usize) -> &'static dyn Configure {
    if index == SETTINGS_CONFIG { &SettingsConfigure } else { CONFIGURES[index] }
}

/// Index by name, resolving names that were merged away (纯文本/高亮 still have to work).
pub(crate) fn by_name(name: &str) -> Option<usize> {
    let name = match name {
        "纯文本" | "高亮" => "默认",
        other => other,
    };
    CONFIGURES.iter().position(|configure| configure.name() == name)
}

/// Public handlers that can present `suffix`, in chooser order.
///
/// A suffix-specific renderer is offered only for the formats it declares. The
/// suffix-agnostic fallback, read-only view and hex view are always available.
pub(crate) fn handler_names(suffix: Option<&str>) -> Vec<String> {
    CONFIGURES
        .iter()
        .filter(|configure| configure.suit().is_empty() || configure.admits(suffix))
        .map(|configure| configure.name().to_owned())
        .collect()
}

/// Resolve a handler a person or a settings file named. Aliases are accepted, the settings form
/// is not, and the answer is the canonical name stored in [`crate::settings::Settings::config_for`].
pub(crate) fn handler_by_name(name: &str) -> Option<usize> {
    by_name(name)
}

/// The name a reader sees. The configuration's own name stays the key that settings files and
/// suffix mappings are written with, so translating never rewrites a reader's file.
pub(crate) fn display_name(name: &str) -> String {
    match name {
        "默认" => crate::i18n::t("config-default"),
        "只读" => crate::i18n::t("config-readonly"),
        "表格" => crate::i18n::t("config-table"),
        "十六进制" => crate::i18n::t("config-hex"),
        "图片" => crate::i18n::t("config-image"),
        "设置" => crate::i18n::t("settings-title"),
        other => other.to_owned(),
    }
}

/// The two forms a tab can be in: rendering (read) or editing (write).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    View,
    #[default]
    Edit,
}

/// Something a renderer produced and keeps around; `bytes` is the cache budget's unit.
mod cache;
pub(crate) use cache::{Artifact, Cache};

mod command;
pub(crate) use command::{Align, Command};

// Part of this module's vocabulary: the pages below say `use super::*` and mean these.
pub(crate) use silens::types::document::{Data, Document};

mod view;
pub use view::View;

mod traits;
pub use traits::{Identity, Parameter, ParameterValues, Render, RenderConfigure};

mod aspect;
pub use self::aspect::Aspect;

mod action;
pub use self::action::{Action, ParamChange, Zoom};

pub(crate) mod typography;
pub use typography::{typography_keys, typography_parameters};

#[cfg(test)]
#[path = "aspect_tests.rs"]
mod aspect_tests;
#[cfg(test)]
#[path = "handlers_tests.rs"]
mod handlers_tests;
#[cfg(test)]
#[path = "name_tests.rs"]
mod name_tests;
