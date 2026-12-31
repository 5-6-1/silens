//! Every frame-level test module, declared from one place so src/main.rs stays small.

/// The one App and the one frame the modules below are driven by.
#[cfg(test)]
pub(crate) mod harness;

#[cfg(test)]
#[path = "editing/caret_cell.rs"]
mod caret_cell;
#[path = "editing/gui_caret_tests.rs"]
mod gui_caret_tests;
#[path = "files/gui_readonly_tests.rs"]
mod gui_readonly_tests;

#[cfg(test)]
#[path = "chrome/gui_band_tests.rs"]
mod gui_band_tests;
#[path = "chrome/gui_font_tests.rs"]
mod gui_font_tests;

#[cfg(test)]
#[path = "commands/gui_tutor_tests.rs"]
mod gui_tutor_tests;

#[cfg(test)]
#[path = "files/gui_binary_tests.rs"]
mod gui_binary_tests;

#[cfg(test)]
#[path = "editing/gui_complete_tests.rs"]
mod gui_complete_tests;

#[cfg(test)]
#[path = "files/gui_member_tests.rs"]
mod gui_member_tests;

#[cfg(test)]
#[path = "chrome/gui_menu_tests.rs"]
mod gui_menu_tests;

#[cfg(test)]
#[path = "commands/gui_empty_tests.rs"]
mod gui_empty_tests;
#[path = "chrome/gui_focus_tests.rs"]
mod gui_focus_tests;
#[path = "commands/gui_multi_tests.rs"]
mod gui_multi_tests;

#[cfg(test)]
#[path = "chrome/gui_toolbar_tests.rs"]
mod gui_toolbar_tests;

#[cfg(test)]
#[path = "files/gui_card_tests.rs"]
mod gui_card_tests;

#[cfg(test)]
#[path = "editing/gui_helix_tests.rs"]
mod gui_helix_tests;

#[path = "pages/gui_markdown_page_tests.rs"]
mod gui_markdown_page_tests;
#[cfg(test)]
#[path = "pages/gui_markdown_tests.rs"]
mod gui_markdown_tests;

#[path = "files/gui_link_tests.rs"]
mod gui_link_tests;

#[path = "files/gui_picture_tests.rs"]
mod gui_picture_tests;

#[path = "files/gui_find_card_tests.rs"]
mod gui_find_card_tests;

#[path = "commands/gui_choose_tests.rs"]
mod gui_choose_tests;
#[cfg(test)]
#[path = "chrome/gui_chord_tests.rs"]
mod gui_chord_tests;
#[path = "files/gui_csv_tests.rs"]
mod gui_csv_tests;
#[path = "files/gui_unsaved_tests.rs"]
mod gui_unsaved_tests;

#[cfg(test)]
#[path = "editing/gui_macro_tests.rs"]
mod gui_macro_tests;

#[cfg(test)]
#[path = "files/gui_label_tests.rs"]
mod gui_label_tests;

#[cfg(test)]
#[path = "commands/gui_shortcut_tests.rs"]
mod gui_shortcut_tests;

#[cfg(test)]
#[path = "editing/gui_insert_tests.rs"]
mod gui_insert_tests;

#[cfg(test)]
#[path = "editing/gui_insert_keys_tests.rs"]
mod gui_insert_keys_tests;

#[cfg(test)]
#[path = "commands/gui_tutor_a_tests.rs"]
mod gui_tutor_a_tests;

#[cfg(test)]
#[path = "commands/gui_tutor_b_tests.rs"]
mod gui_tutor_b_tests;

#[cfg(test)]
#[path = "chrome/gui_view_tests.rs"]
mod gui_view_tests;
/// Wrapping is one property of the window, not a knob of a file type.
#[path = "pages/gui_wrap_tests.rs"]
mod gui_wrap_tests;

#[cfg(test)]
#[path = "editing/gui_helix_menu_tests.rs"]
mod gui_helix_menu_tests;

#[cfg(test)]
#[path = "chrome/gui_status_prompt_tests.rs"]
mod gui_status_prompt_tests;
#[cfg(test)]
#[path = "chrome/gui_status_tests.rs"]
mod gui_status_tests;

#[cfg(test)]
#[path = "commands/gui_command_tests.rs"]
mod gui_command_tests;

#[cfg(test)]
#[path = "editing/gui_repeat_tests.rs"]
mod gui_repeat_tests;

#[cfg(test)]
#[path = "commands/gui_tests.rs"]
mod gui_tests;

#[path = "chrome/gui_click_tests.rs"]
mod gui_click_tests;
#[cfg(test)]
#[path = "chrome/gui_pointer_truth_tests.rs"]
mod gui_pointer_truth_tests;

#[cfg(test)]
#[path = "editing/gui_undo_tests.rs"]
mod gui_undo_tests;

#[cfg(test)]
#[path = "files/gui_hex_tests.rs"]
mod gui_hex_tests;

#[cfg(test)]
#[path = "editing/gui_edit_group_tests.rs"]
mod gui_edit_group_tests;

#[cfg(test)]
#[path = "editing/gui_trim_tests.rs"]
mod gui_trim_tests;

#[cfg(test)]
#[path = "pages/gui_vertical_tests.rs"]
mod gui_vertical_tests;

#[cfg(test)]
#[path = "chrome/gui_strip_tests.rs"]
mod gui_strip_tests;

#[cfg(test)]
#[path = "pages/gui_switch_place_tests.rs"]
mod gui_switch_place_tests;
