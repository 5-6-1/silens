//! Every frame-level test module, declared from one place so src/main.rs stays small.

/// The one App and the one frame the modules below are driven by.
#[cfg(test)]
pub(crate) mod harness;

#[cfg(test)]
#[path = "gui_caret_tests.rs"]
mod gui_caret_tests;
#[path = "gui_readonly_tests.rs"]
mod gui_readonly_tests;

#[cfg(test)]
#[path = "gui_band_tests.rs"]
mod gui_band_tests;

#[cfg(test)]
#[path = "gui_tutor_tests.rs"]
mod gui_tutor_tests;

#[cfg(test)]
#[path = "gui_binary_tests.rs"]
mod gui_binary_tests;

#[cfg(test)]
#[path = "gui_complete_tests.rs"]
mod gui_complete_tests;

#[cfg(test)]
#[path = "gui_member_tests.rs"]
mod gui_member_tests;

#[cfg(test)]
#[path = "gui_menu_tests.rs"]
mod gui_menu_tests;
mod gui_multi_tests;

#[cfg(test)]
#[path = "gui_toolbar_tests.rs"]
mod gui_toolbar_tests;

#[cfg(test)]
#[path = "gui_card_tests.rs"]
mod gui_card_tests;

#[cfg(test)]
#[path = "gui_helix_tests.rs"]
mod gui_helix_tests;

#[path = "gui_markdown_page_tests.rs"]
mod gui_markdown_page_tests;
#[cfg(test)]
#[path = "gui_markdown_tests.rs"]
mod gui_markdown_tests;

#[path = "gui_link_tests.rs"]
mod gui_link_tests;

#[path = "gui_find_card_tests.rs"]
mod gui_find_card_tests;

mod gui_choose_tests;
#[cfg(test)]
#[path = "gui_chord_tests.rs"]
mod gui_chord_tests;
mod gui_csv_tests;
mod gui_unsaved_tests;

#[cfg(test)]
#[path = "gui_macro_tests.rs"]
mod gui_macro_tests;

#[cfg(test)]
#[path = "gui_label_tests.rs"]
mod gui_label_tests;

#[cfg(test)]
#[path = "gui_shortcut_tests.rs"]
mod gui_shortcut_tests;

#[cfg(test)]
#[path = "gui_insert_tests.rs"]
mod gui_insert_tests;

#[cfg(test)]
#[path = "gui_insert_keys_tests.rs"]
mod gui_insert_keys_tests;

#[cfg(test)]
#[path = "gui_tutor_a_tests.rs"]
mod gui_tutor_a_tests;

#[cfg(test)]
#[path = "gui_tutor_b_tests.rs"]
mod gui_tutor_b_tests;

#[cfg(test)]
#[path = "gui_view_tests.rs"]
mod gui_view_tests;

#[cfg(test)]
#[path = "gui_helix_menu_tests.rs"]
mod gui_helix_menu_tests;

#[cfg(test)]
#[path = "gui_status_tests.rs"]
mod gui_status_tests;

#[cfg(test)]
#[path = "gui_command_tests.rs"]
mod gui_command_tests;

#[cfg(test)]
#[path = "gui_repeat_tests.rs"]
mod gui_repeat_tests;

#[cfg(test)]
#[path = "gui_tests.rs"]
mod gui_tests;

#[path = "gui_click_tests.rs"]
mod gui_click_tests;
#[cfg(test)]
mod gui_pointer_truth_tests;

#[cfg(test)]
#[path = "gui_undo_tests.rs"]
mod gui_undo_tests;

#[cfg(test)]
#[path = "gui_hex_tests.rs"]
mod gui_hex_tests;

#[cfg(test)]
#[path = "gui_edit_group_tests.rs"]
mod gui_edit_group_tests;

#[cfg(test)]
#[path = "gui_trim_tests.rs"]
mod gui_trim_tests;

#[cfg(test)]
#[path = "gui_vertical_tests.rs"]
mod gui_vertical_tests;

#[cfg(test)]
#[path = "gui_strip_tests.rs"]
mod gui_strip_tests;

#[cfg(test)]
#[path = "gui_compare_tests.rs"]
mod gui_compare_tests;

#[cfg(test)]
#[path = "gui_image_facts_tests.rs"]
mod gui_image_facts_tests;

#[cfg(test)]
#[path = "gui_table_follow_tests.rs"]
mod gui_table_follow_tests;

#[cfg(test)]
#[path = "gui_json_follow_tests.rs"]
mod gui_json_follow_tests;

#[cfg(test)]
#[path = "gui_switch_place_tests.rs"]
mod gui_switch_place_tests;

#[cfg(test)]
#[path = "gui_svg_follow_tests.rs"]
mod gui_svg_follow_tests;
