//! Checks that every default value and its explanation are written out, and that the quick
//! view state stays in `view.conf` instead of the settings draft.

use super::*;

#[test]
fn view_state_persists_without_being_written_back_into_the_settings_file() {
    let dir = std::env::temp_dir().join(format!("silens-view-state-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.conf");
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            let settings = Settings {
                font_size: 23.0,
                wrap: true,
                theme: "dark".to_owned(),
                theme_pack: true,
                theme_name: "dracula".to_owned(),
                brightness: -3,
                session: vec!["notes.md\tEdit\tMarkdown\t".to_owned()],
                last_path: Some(std::path::PathBuf::from(r"C:\docs\notes.md")),
                mount: vec!["dark".to_owned()],
                ..Settings::default()
            };
            settings.save();
            let main = std::fs::read_to_string(&path).unwrap();
            let view = std::fs::read_to_string(dir.join("view.conf")).unwrap();
            assert!(!main.contains("Font size"), "{main}");
            assert!(!main.contains("Wrap lines = true"), "{main}");
            // The keyboard list may name the Wrap action, but the quick toggle lives only in view.conf.
            assert!(main.contains("Wrap lines = none"), "{main}");
            assert!(main.contains("Tab width = 4"), "{main}");
            assert!(main.contains("Toolbar buttons = \"\""), "{main}");
            assert!(view.contains("Size = 23"), "{view}");
            assert!(view.contains("Wrap lines = true"), "{view}");
            assert!(view.contains("Theme.now = Dark"), "{view}");
            assert!(view.contains("Enable theme pack = true"), "{view}");
            assert!(view.contains("Theme pack = \"dracula\""), "{view}");
            assert!(view.contains("session = [\"notes.md\\tEdit\\tMarkdown\\t\"]"), "{view}");
            let back = Settings::try_load().expect("both halves load");
            assert_eq!(back.font_size, 23.0);
            assert!(back.wrap);
            assert_eq!(back.theme, "dark");
            assert!(back.theme_pack);
            assert_eq!(back.theme_name, "dracula");
            assert_eq!(back.brightness, -3);
            assert_eq!(back.session, settings.session);
            assert_eq!(back.last_path, settings.last_path);
            assert_eq!(back.mount, settings.mount);
            back.save_view();
            assert_eq!(std::fs::read_to_string(&path).unwrap(), main);
            let mut changed = back.clone();
            changed.brightness = 4;
            changed.save_view();
            assert_eq!(Settings::try_load().unwrap().brightness, 4);
            assert_eq!(std::fs::read_to_string(&path).unwrap(), main);
        });
    });
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn every_locale_writes_each_default_setting_with_its_explanation() {
    use crate::i18n;
    for locale in i18n::ALL.iter().copied().chain(std::iter::once(i18n::Locale::En)) {
        let settings = Settings::default_for(locale);
        let text = i18n::with_locale(locale, || settings.render_settings());
        let rows: Vec<_> =
            fields::ALL.iter().filter(|field| !fields::immediate(field.id)).collect();
        for field in &rows {
            let label = super::super::words::label(field, locale);
            assert!(text.contains(&format!("{label} = ")), "{label} missing in {locale:?}:\n{text}");
            assert!(
                text.contains(&format!("{label}.hint = ")),
                "{label} has no explanation in {locale:?}:\n{text}"
            );
        }
        // Every field, the four language-service switches and the key mode explain themselves.
        assert_eq!(text.matches(".hint = ").count(), rows.len() + 4 + 1, "{locale:?}:\n{text}");
        let back = i18n::with_locale(locale, || Settings::parse(&text));
        assert_eq!(
            i18n::with_locale(locale, || back.render_settings()),
            text,
            "the defaults round-trip in {locale:?}:\n{text}"
        );
    }
}

#[test]
fn view_state_writes_each_default_with_its_explanation_and_reads_back() {
    use crate::i18n;
    for locale in i18n::ALL.iter().copied().chain(std::iter::once(i18n::Locale::En)) {
        let settings = Settings::default_for(locale);
        let text = i18n::with_locale(locale, || super::super::view::render(&settings));
        let rows: Vec<_> = fields::ALL.iter().filter(|field| fields::immediate(field.id)).collect();
        for field in &rows {
            let label = super::super::words::label(field, locale);
            assert!(text.contains(&format!("{label} = ")), "{label} missing in {locale:?}:\n{text}");
            assert!(
                text.contains(&format!("{label}.hint = ")),
                "{label} has no explanation in {locale:?}:\n{text}"
            );
        }
        assert_eq!(text.matches(".hint = ").count(), rows.len(), "{locale:?}:\n{text}");
        let mut restored = Settings {
            font_size: 40.0,
            wrap: true,
            theme: "dark".to_owned(),
            theme_pack: true,
            theme_name: "dracula".to_owned(),
            brightness: 5,
            ..Settings::default()
        };
        assert!(i18n::with_locale(locale, || super::super::view::overlay(&text, &mut restored)));
        assert_eq!(restored.font_size, settings.font_size);
        assert_eq!(restored.wrap, settings.wrap);
        assert_eq!(restored.theme, settings.theme);
        assert_eq!(restored.theme_pack, settings.theme_pack);
        assert_eq!(restored.theme_name, settings.theme_name);
        assert_eq!(restored.brightness, settings.brightness);
    }
}
