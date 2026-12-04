//! Tests for the settings file: the text it writes, the keys the command line uses, and the
//! per-suffix rules that ride on both.

use super::Settings;
use crate::settings::Unset;

/// A test binary loads and saves settings the way the app does, so it must not touch the file the
/// reader's own window reads: an action that persists would otherwise change the next launch.
#[test]
fn a_test_run_keeps_to_its_own_file() {
    let path = super::path().expect("a settings path");
    assert!(
        path.starts_with(std::env::temp_dir()),
        "tests read and write a throwaway file, not {}",
        path.display()
    );
}

/// The command line sets a value by the key the file uses; the file must agree.
#[test]
fn a_value_set_by_key_reads_back_through_get() {
    let mut settings = Settings::default();
    assert!(settings.set("font_size", "15").is_ok());
    assert_eq!(settings.get("font_size").as_deref(), Some("15"));
    assert!(settings.set("wrap", "true").is_ok());
    assert_eq!(settings.get("wrap").as_deref(), Some("true"));
    assert!(settings.set("compare", "true").is_ok());
    assert_eq!(settings.get("compare").as_deref(), Some("true"));
    assert!(settings.set("config_for.rs", "Markdown").is_ok());
    assert_eq!(settings.get("config_for.rs").as_deref(), Some("Markdown"));
    // An empty value removes the per-suffix entry instead of storing "".
    assert!(settings.set("config_for.rs", "").is_ok());
    assert_eq!(settings.get("config_for.rs"), None);
    assert!(settings.set("no_such_key", "1").is_err());
    assert!(settings.set("font_size", "big").is_err());
}

/// A key that does not exist and a value a key cannot hold are different failures, and a reader
/// who typed `settings set brightness 50` must not be sent looking for a typo in the key.
#[test]
fn a_refusal_says_whether_the_key_or_the_value_was_wrong() {
    let mut settings = Settings::default();
    assert_eq!(settings.set("no_such_key", "1"), Err(Unset::Unknown));
    assert_eq!(settings.set("brightness", "50"), Err(Unset::Value));
    assert_eq!(settings.set("font_size", "big"), Err(Unset::Value));
    assert_eq!(settings.set("font_size", "4"), Err(Unset::Value), "out of range, not absent");
    assert_eq!(settings.set("renderer", "metal"), Err(Unset::Value));
    assert_eq!(settings.set("brightness", "-3"), Ok(()));
    // A binding must name an action this build knows; the action is the key, so that is Unknown.
    assert_eq!(settings.set("key.no_such_action", "Ctrl+Q"), Err(Unset::Unknown));
    assert_eq!(settings.set("key.save", "not-a-chord"), Err(Unset::Value));
}

/// The text `settings` prints is the text the next launch reads.
#[test]
fn what_render_writes_is_what_parse_reads() {
    let mut settings = Settings::default();
    assert!(settings.set("typography.rs", "size=15").is_ok());
    assert!(settings.set("config_for.txt", "Markdown").is_ok());
    assert!(settings.set("auto_load_large", "false").is_ok());
    assert!(settings.set("tools", "save, goto, no_such_tool").is_ok());
    assert!(settings.set("mica", "true").is_ok());
    let back = Settings::parse(&settings.render());
    assert_eq!(back.get("typography.rs").as_deref(), Some("size=15"));
    assert_eq!(back.get("config_for.txt").as_deref(), Some("Markdown"));
    assert!(!back.auto_load_large);
    assert!(back.mica, "a setting that is written but not read is a setting that does nothing");
    // The list keeps the reader's order, and a name this build does not know is kept rather than
    // silently dropped: the bar skips it, so a settings file shared with a later build survives
    // a save here.
    assert_eq!(back.tools, vec!["save".to_owned(), "goto".to_owned(), "no_such_tool".to_owned()]);
    assert!(crate::app::toolbar::Tool::parse("no_such_tool").is_none());
    assert_eq!(
        crate::app::toolbar::Tool::parse("goto").map(crate::app::toolbar::Tool::name),
        Some("goto")
    );
}

/// The settings file stores typography per configuration name; this pins the format.
#[test]
fn the_syntax_choice_round_trips_through_a_text_block() {
    // The panel writes it, the next launch must read it back: a per-suffix language.
    let mut settings = Settings::default();
    settings.syntax.insert("txt".to_owned(), "rust".to_owned());
    // One line, in the shape `save` writes it; `load` is the reader under test.
    let mut text = String::new();
    for (suffix, language) in &settings.syntax {
        text.push_str(&format!("syntax.{suffix} = {language}\n"));
    }
    assert_eq!(text, "syntax.txt = rust\n");
    let parsed = Settings::parse(&text);
    assert_eq!(parsed.syntax.get("txt").map(String::as_str), Some("rust"));
}

#[test]
fn typography_round_trips_through_a_text_block() {
    let mut settings = Settings::default();
    settings.typography.insert("纯文本".to_owned(), "1,16,1".to_owned());
    settings.typography.insert("Markdown".to_owned(), "2,14,0".to_owned());
    let text = settings.render();
    let loaded = Settings::parse(&text);
    assert_eq!(loaded.typography.len(), 2);
    assert_eq!(loaded.typography["纯文本"], "1,16,1");
    assert_eq!(loaded.typography["Markdown"], "2,14,0");
}

/// A suffix's own parameter values: the file keeps them, the command line sets them.
#[test]
fn a_rule_for_a_suffix_round_trips_through_the_file() {
    let mut settings = Settings::default();
    assert!(settings.set("rule.log.size", "16").is_ok());
    assert!(settings.set("rule.log.wrap", "1").is_ok());
    assert_eq!(settings.get("rule.log.size").as_deref(), Some("16"));
    let back = Settings::parse(&settings.render());
    assert_eq!(back.rule["log"]["size"], 16.0);
    assert_eq!(back.rule["log"]["wrap"], 1.0);
    // Clearing the field, then the last field, leaves nothing behind.
    assert!(settings.set("rule.log.size", "").is_ok());
    assert_eq!(settings.get("rule.log.size"), None);
    assert!(settings.set("rule.log.wrap", "").is_ok());
    assert!(!settings.rule.contains_key("log"), "an empty suffix is not written");
    assert!(settings.set("rule.log.size", "big").is_err(), "a rule holds a number");
}

/// A suffix is a file's last extension, so a key may not spell two of them.
///
/// `rule.tar.gz.size` used to be accepted and written: it matched the tab suffix `tar.gz`, which
/// no file has (`x.tar.gz` is `gz`), so the value was stored, read back, and never applied.
#[test]
fn a_key_may_not_spell_a_suffix_with_a_dot_in_it() {
    let mut settings = Settings::default();
    assert_eq!(settings.set("rule.tar.gz.size", "11"), Err(Unset::Dotted));
    assert_eq!(settings.set("config_for.tar.gz", "只读"), Err(Unset::Dotted));
    assert_eq!(settings.set("syntax.min.js", "javascript"), Err(Unset::Dotted));
    assert!(!settings.rule.contains_key("tar.gz"), "a refused key writes nothing");
    assert!(settings.config_for.is_empty() && settings.syntax.is_empty());
    // The last segment on its own is the key that does match such a file.
    assert!(settings.set("rule.gz.size", "11").is_ok());
    assert!(settings.set("config_for.gz", "只读").is_ok());
    // A configuration name is not a suffix and keeps its dots, if it ever has any.
    assert!(settings.set("typography.默认", "1,15,1").is_ok());
}
