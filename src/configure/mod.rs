//! Configurations: the traits a renderer implements, and the registry that lists them.

#[path = "blink.rs"]
pub(crate) mod blink;
#[path = "rendering/centred.rs"]
pub(crate) mod centred;
// Some editing helpers are for the settings page, which is being wired to this model now.
#[allow(dead_code)]
pub(crate) mod conf;
mod csv;
#[path = "builtin/csv_cells.rs"]
pub(crate) mod csv_cells;
#[path = "dispatch/edit.rs"]
mod edit;
#[path = "rendering/grammars.rs"]
mod grammars;
#[path = "builtin/hex.rs"]
pub(crate) mod hex;
#[path = "rendering/hex_select.rs"]
pub(crate) mod hex_select;
#[path = "dispatch/host.rs"]
mod host;
#[path = "builtin/image.rs"]
mod image;
#[path = "rendering/image_size.rs"]
pub(crate) mod image_size;
pub(crate) mod input;
#[path = "input_facts.rs"]
pub(crate) mod input_facts;
mod json;
#[path = "dispatch/mappings.rs"]
mod mappings;
pub(crate) mod markdown;
#[path = "rendering/markdown_outline.rs"]
mod markdown_outline;
#[path = "rendering/markdown_outline_panel.rs"]
mod markdown_outline_panel;
pub(crate) use markdown_outline_panel::{
    OutlineDrag, OutlineRow, outline_divider, outline_list, page_columns,
};
#[path = "rendering/overlay.rs"]
mod overlay;
pub(crate) mod plain;
#[path = "rendering/scroll_look.rs"]
pub(crate) mod scroll_look;
#[path = "rendering/scroll_rail.rs"]
pub(crate) mod scroll_rail;
#[path = "dispatch/settings_config.rs"]
pub(crate) mod settings_config;
#[path = "builtin/svg.rs"]
mod svg;
#[path = "rendering/text.rs"]
mod text;
#[path = "rendering/viewer_scroll.rs"]
pub(crate) mod viewer_scroll;
#[path = "rendering/zoom_row.rs"]
pub(crate) mod zoom_row;

pub(crate) use csv::CsvConfigure;
pub(crate) use edit::{Configure, Layers};

pub(crate) use hex::HexConfigure;
pub(crate) use host::Host;
pub(crate) use image::ImageConfigure;
pub(crate) use json::JsonConfigure;
pub(crate) use mappings::Mappings;
pub(crate) use markdown::MarkdownConfigure;
// Phase 3 puts a layer on top of a page with this; today the cards draw their own areas.
#[allow(unused_imports)]
pub(crate) use overlay::OverlayScope;
pub(crate) use settings_config::SettingsConfigure;
pub(crate) use svg::SvgConfigure;
pub(crate) use text::{DefaultConfigure, syntax_hint};

/// Configurations, in match order: the first admitting a suffix wins. The settings form is an
/// ordinary `.conf` renderer; large files open on the default configuration and the tab's
/// read-only guard refuses input until the reader asks for the whole file.
pub(crate) static CONFIGURES: [&dyn Configure; 8] = [
    &MarkdownConfigure,
    &CsvConfigure,
    &JsonConfigure,
    &SvgConfigure,
    &ImageConfigure,
    &SettingsConfigure,
    &DefaultConfigure,
    &HexConfigure,
];

/// Indices of the specialized handlers in [`CONFIGURES`].
pub(crate) const PLAIN_CONFIG: usize = 6;
/// The ordinary configuration that presents a `.conf` file as settings cards.
pub(crate) const SETTINGS_CONFIG: usize = 5;

/// The per-file read-only switch of the default configuration.
pub(crate) const READONLY_PARAMETER: Parameter = Parameter::switch("readonly", "只读", false);

/// The key-mode switch of the default configuration. It is a window setting
/// (`[window] key.mode`), presented as a parameter because it only serves the default
/// configuration, not a separate entry in the menus.
pub(crate) const HELIX_PARAMETER: Parameter = Parameter::switch("helix", "Helix", false);

/// The handler behind a resolved index.
pub(crate) fn configure(index: usize) -> &'static dyn Configure {
    CONFIGURES[index]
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
/// suffix-agnostic fallback and hex view are always available.
pub(crate) fn handler_names(suffix: Option<&str>) -> Vec<String> {
    CONFIGURES
        .iter()
        .enumerate()
        .filter(|(index, _)| handler_available(*index, suffix))
        .map(|(_, configure)| configure.name().to_owned())
        .collect()
}

/// Whether the chooser offers `index` for `suffix`, and therefore whether a saved
/// `config_for.<suffix>` naming it is meaningful. Explicit-read views such as 十六进制 work for
/// every format even though they do not claim a suffix, so this is not `admits` alone.
pub(crate) fn handler_available(index: usize, suffix: Option<&str>) -> bool {
    CONFIGURES
        .get(index)
        .is_some_and(|configure| configure.suit().is_empty() || configure.admits(suffix))
}

/// Resolve a handler a person or a settings file named. Aliases are accepted and the answer is
/// the canonical name stored in [`crate::settings::Settings::config_for`].
pub(crate) fn handler_by_name(name: &str) -> Option<usize> {
    by_name(name)
}

/// The name a reader sees. The configuration's own name stays the key that settings files and
/// suffix mappings are written with, so translating never rewrites a reader's file.
pub(crate) fn display_name(name: &str) -> String {
    match name {
        "默认" => crate::i18n::t("config-default"),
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
#[path = "rendering/cache.rs"]
mod cache;
pub(crate) use cache::{Artifact, Cache};

#[path = "dispatch/command.rs"]
mod command;
pub(crate) use command::{Align, Command, EditRun};

// Part of this module's vocabulary: the pages below say `use super::*` and mean these.
pub(crate) use silens::types::document::{Data, Document};

#[path = "dispatch/view.rs"]
mod view;
pub use view::View;

#[path = "dispatch/traits.rs"]
mod traits;
pub use traits::{Identity, Render, RenderConfigure};

/// The CPUI render contract exists only in CPUI builds while egui stays the shipped frontend.
#[cfg(feature = "cpui")]
#[path = "dispatch/cpui.rs"]
mod cpui;
#[cfg(feature = "cpui")]
pub(crate) use cpui::{CpuiPalette, CpuiRender, CpuiSyntax};

#[path = "dispatch/value.rs"]
mod value;
pub use self::value::{Parameter, ParameterValue, ParameterValues};

#[path = "dispatch/aspect.rs"]
mod aspect;
pub use self::aspect::Aspect;

#[path = "dispatch/action.rs"]
mod action;
pub use self::action::{Action, ParamChange, Zoom};

#[path = "rendering/typography.rs"]
pub(crate) mod typography;
pub use typography::{typography_keys, typography_parameters};

#[cfg(test)]
#[path = "dispatch/aspect_tests.rs"]
mod aspect_tests;
#[cfg(test)]
#[path = "dispatch/dependency_tests.rs"]
mod dependency_tests;
#[cfg(test)]
#[path = "dispatch/handlers_tests.rs"]
mod handlers_tests;
#[cfg(test)]
#[path = "dispatch/input_facts_guard_tests.rs"]
mod input_facts_guard_tests;
#[cfg(test)]
#[path = "dispatch/name_tests.rs"]
mod name_tests;
