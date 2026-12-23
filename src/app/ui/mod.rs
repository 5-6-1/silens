//! The window: frame, menus, panels, the status strips and the widgets that fill them.
//!
//! The group re-exports its parent so a file here keeps saying `super::doc`, and the parent
//! re-exports the group so the rest of the crate keeps its old names (`crate::app::frame`).

/// The parent's names, so a file here keeps the paths it was moved with.
use super::*;

pub(crate) mod actions;
pub(crate) mod appearance;
pub(crate) mod busy;
pub(crate) mod caption_buttons;
pub(crate) mod complete;
pub(crate) mod complete_keys;
pub(crate) mod complete_view;
pub(crate) mod complete_words;
pub(crate) mod context_menu;
pub(crate) mod dialog;
pub(crate) mod dropped;
pub(crate) mod file_dialog;
pub(crate) mod files_window;
pub(crate) mod find_bar;
mod font_files;
pub(crate) mod font_names;
pub(crate) mod fonts;
pub(crate) mod frame;
pub(crate) mod icons;
pub(crate) mod icons_ink;
pub(crate) mod icons_names;
pub(crate) mod keyboard;
pub(crate) mod keymap;
pub(crate) mod keys_find;
pub(crate) mod layers_cmd;
pub(crate) mod menu;
pub(crate) mod menu_badge;
pub(crate) mod menu_recent;
pub(crate) mod menu_row;
mod menu_step;
pub(crate) mod menu_strip;
pub(crate) mod menu_syntax;
pub(crate) mod notice;
pub(crate) mod notice_log;
pub(crate) mod outline;
pub(crate) mod outline_panel;
pub(crate) mod overlays;
pub(crate) mod overlays_caret;
pub(crate) mod pending_card;
pub(crate) mod probe;
pub(crate) mod quick;
pub(crate) mod quick_rank;
pub(crate) mod rename_card;
#[cfg(test)]
pub(crate) mod settings_config;
pub(crate) mod settings_controls;
pub(crate) mod settings_diagnostics;
pub(crate) mod settings_directory;
pub(crate) mod settings_document;
pub(crate) mod settings_guide;
pub(crate) mod settings_note;
pub(crate) mod settings_page;
pub(crate) mod settings_watch;
pub(crate) mod shortcut;
pub(crate) mod shortcuts;
pub(crate) mod sidebar;
pub(crate) mod sidebar_replace;
pub(crate) mod sidebar_tree;
pub(crate) mod status;
pub(crate) mod status_place;
pub(crate) mod tab_keys;
pub(crate) mod tab_path;
pub(crate) mod tab_ring;
pub(crate) mod tabs;
pub(crate) mod tabs_lazy;
pub(crate) mod toolbar;
pub(crate) mod typography;
pub(crate) mod unsaved_card;
pub(crate) mod window;
