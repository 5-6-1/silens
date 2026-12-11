//! The catalogue is only as good as its holes: a key that exists in one language and not another
//! draws an English word in the middle of a Japanese menu, and nothing crashes.

use super::*;

fn en(key: &str) -> Option<String> {
    render(Locale::En, key, None)
}

fn zh(key: &str) -> Option<String> {
    render(Locale::ZhHans, key, None)
}

fn plural(locale: Locale, count: f64) -> String {
    let mut args = FluentArgs::new();
    args.set("count", count);
    render(locale, "notices-title", Some(&args)).expect("the count message exists")
}

#[test]
fn every_shipped_catalogue_defines_the_same_keys() {
    let reference = ids(Locale::En);
    assert!(reference.len() > 10, "the catalogue is not empty");
    for &locale in ALL {
        assert_eq!(ids(locale), reference, "{:?} is out of step with English", locale.code());
    }
}

#[test]
fn the_same_key_reads_in_each_language() {
    assert_eq!(en("menu-file").as_deref(), Some("File"));
    assert_eq!(zh("menu-file").as_deref(), Some("文件"));
    assert_eq!(en("menu-edit-find").as_deref(), Some("Find / Replace"));
    assert_eq!(zh("menu-edit-find").as_deref(), Some("查找 / 替换"));
}

#[test]
fn a_key_missing_from_the_catalogue_shows_itself() {
    assert_eq!(en("no.such.key"), None);
    assert_eq!(zh("no.such.key"), None);
}

#[test]
fn a_plural_picks_the_category_the_language_needs() {
    // English has two categories, Chinese one: the same message, the same argument.
    assert_eq!(plural(Locale::En, 1.0), "Message log · 1 message");
    assert_eq!(plural(Locale::En, 3.0), "Message log · 3 messages");
    assert_eq!(plural(Locale::ZhHans, 3.0), "消息历史 · 3 条");
}

#[test]
fn a_hint_takes_its_variable_inside_the_sentence() {
    let mut args = FluentArgs::new();
    args.set("shortcut", "Ctrl+B");
    assert_eq!(
        render(Locale::ZhHans, "menu-sidebar_hint", Some(&args)).as_deref(),
        Some("侧边栏（Ctrl+B）")
    );
    assert_eq!(
        render(Locale::En, "menu-sidebar_hint", Some(&args)).as_deref(),
        Some("Sidebar (Ctrl+B)")
    );
}

#[test]
fn windows_language_codes_map_onto_the_catalogues() {
    assert_eq!(Locale::from_code("zh"), Some(Locale::ZhHans));
    assert_eq!(Locale::from_code("zh-CN"), Some(Locale::ZhHans));
    assert_eq!(Locale::from_code("zh_TW"), Some(Locale::ZhHant));
    assert_eq!(Locale::from_code("ZH-Hant"), Some(Locale::ZhHant));
    assert_eq!(Locale::from_code("en-GB"), Some(Locale::En));
    assert_eq!(Locale::from_code("pt-BR"), Some(Locale::PtBr));
    assert_eq!(Locale::from_code("auto"), None);
    assert_eq!(Locale::from_code(""), None);
    assert_eq!(Locale::from_code("klingon"), None);
}

#[test]
fn a_language_without_a_catalogue_yet_reads_english() {
    // Named in a settings file but not translated: English is better than half a window.
    assert_eq!(resolve("ja"), Locale::En);
    assert_eq!(resolve("zh-Hant"), Locale::En);
    assert_eq!(resolve("zh-Hans"), Locale::ZhHans);
    assert_eq!(resolve("en"), Locale::En);
}

#[test]
fn english_carries_no_chinese_mark_or_character() {
    use fluent_syntax::ast::{Entry, PatternElement};
    // A Chinese bracket left in an English sentence is the tell of a string copied and half
    // translated. The catalogue is the one place where the punctuation is part of the sentence,
    // so the check belongs here rather than in a screenshot review.
    let resource = match fluent_syntax::parser::parse::<&str>(Locale::En.source()) {
        Ok(resource) => resource,
        Err((_, errors)) => panic!("en.ftl does not parse: {errors:?}"),
    };
    let mut bad = Vec::new();
    for entry in resource.body {
        let Entry::Message(message) = entry else {
            continue;
        };
        let Some(pattern) = message.value else {
            continue;
        };
        for element in pattern.elements {
            let PatternElement::TextElement { value } = element else {
                continue;
            };
            if value.chars().any(|c| {
                matches!(
                    c,
                    '「' | '」'
                        | '【'
                        | '】'
                        | '、'
                        | '。'
                        | '；'
                        | '：'
                        | '！'
                        | '？'
                        | '（'
                        | '）'
                ) || ('\u{4E00}'..='\u{9FFF}').contains(&c)
            }) {
                bad.push(format!("{}: {value}", message.id.name));
            }
        }
    }
    assert!(bad.is_empty(), "Chinese text or punctuation in English: {bad:?}");
}
