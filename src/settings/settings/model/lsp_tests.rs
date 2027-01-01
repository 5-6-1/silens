//! Round-trip checks for the language-service section in `settings.conf`.

use super::super::{parse, render};
use super::super::super::Settings;
use crate::configure::conf::{ConfigDocument, Item};

#[test]
fn defaults_write_the_language_service_section_without_custom_entries() {
    let text = render(&Settings::default());
    for line in [
        "lsp.enabled = false",
        "lsp.inlay_hints = true",
        "lsp.on_type_formatting = false",
        "lsp.semantic_colors = true",
    ] {
        assert!(text.contains(line), "{line} missing:\n{text}");
    }
    for hint in [
        "settings-hint-lsp-enabled",
        "settings-hint-lsp-inlay_hints",
        "settings-hint-lsp-on_type_formatting",
        "settings-hint-lsp-semantic_colors",
    ] {
        assert!(text.contains(&crate::i18n::t(hint)), "{hint} missing:\n{text}");
    }
    let dynamic: Vec<String> = ConfigDocument::parse(&text)
        .sections
        .iter()
        .flat_map(|section| &section.items)
        .filter_map(|item| match item {
            Item::Setting(setting) => Some(setting.key.clone()),
            _ => None,
        })
        .filter(|key| key.starts_with("lsp.server.") || key.starts_with("lsp.approved."))
        .collect();
    assert!(dynamic.is_empty(), "{dynamic:?}\n{text}");
}

#[test]
fn the_language_service_section_round_trips() {
    let mut settings = Settings {
        lsp_enabled: true,
        lsp_inlay_hints: false,
        lsp_on_type_formatting: true,
        lsp_semantic_colors: false,
        ..Settings::default()
    };
    settings.lsp_servers.insert("rust".to_owned(), "rust-analyzer --stdio".to_owned());
    settings.lsp_approved.push("C:\\work\\demo\trust\tcommand --stdio".to_owned());

    let text = render(&settings);
    assert!(text.contains("[语言服务]"));
    assert!(text.contains("lsp.enabled = true"));
    assert!(text.contains("lsp.inlay_hints = false"));
    assert!(text.contains("lsp.on_type_formatting = true"));
    assert!(text.contains("lsp.semantic_colors = false"));
    assert!(text.contains("lsp.server.rust = \"rust-analyzer --stdio\""));

    let parsed = parse(&text).unwrap_or_else(|| {
        panic!("the rendered settings stay readable:\n{text}\n{:?}", super::super::diagnose(&text))
    });
    assert_eq!(parsed.lsp_enabled, settings.lsp_enabled);
    assert_eq!(parsed.lsp_inlay_hints, settings.lsp_inlay_hints);
    assert_eq!(parsed.lsp_on_type_formatting, settings.lsp_on_type_formatting);
    assert_eq!(parsed.lsp_semantic_colors, settings.lsp_semantic_colors);
    assert_eq!(parsed.lsp_servers, settings.lsp_servers);
    assert_eq!(parsed.lsp_approved, settings.lsp_approved);
}

#[test]
fn a_wrong_shape_in_the_language_service_section_is_rejected() {
    let text = format!("{}\n[语言服务]\nlsp.enabled = \"yes\"\n", crate::configure::conf::TYPED_HEADER);
    assert!(parse(&text).is_none());
}
