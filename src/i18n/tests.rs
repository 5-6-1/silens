//! The catalogue is only as good as its holes: a key that exists in one language and not another
//! draws an English word in the middle of a Japanese menu, and nothing crashes.

use super::*;

fn en(key: &str) -> Option<String> {
    render(Locale::En, key, None)
}

fn zh(key: &str) -> Option<String> {
    render(Locale::ZhHans, key, None)
}

fn hant(key: &str) -> Option<String> {
    render(Locale::ZhHant, key, None)
}

fn ja(key: &str) -> Option<String> {
    render(Locale::Ja, key, None)
}

fn ko(key: &str) -> Option<String> {
    render(Locale::Ko, key, None)
}

fn de(key: &str) -> Option<String> {
    render(Locale::De, key, None)
}

fn fr(key: &str) -> Option<String> {
    render(Locale::Fr, key, None)
}

fn es(key: &str) -> Option<String> {
    render(Locale::Es, key, None)
}

fn pt_br(key: &str) -> Option<String> {
    render(Locale::PtBr, key, None)
}

fn ru(key: &str) -> Option<String> {
    render(Locale::Ru, key, None)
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
    assert_eq!(Locale::from_code("ko"), Some(Locale::Ko));
    assert_eq!(Locale::from_code("ko-KR"), Some(Locale::Ko));
    assert_eq!(Locale::from_code("de"), Some(Locale::De));
    assert_eq!(Locale::from_code("de-AT"), Some(Locale::De));
    assert_eq!(Locale::from_code("fr"), Some(Locale::Fr));
    assert_eq!(Locale::from_code("fr-CA"), Some(Locale::Fr));
    assert_eq!(Locale::from_code("es"), Some(Locale::Es));
    assert_eq!(Locale::from_code("es-419"), Some(Locale::Es));
    assert_eq!(Locale::from_code("es-MX"), Some(Locale::Es));
    assert_eq!(Locale::from_code("ru"), Some(Locale::Ru));
    assert_eq!(Locale::from_code("ru-RU"), Some(Locale::Ru));
    assert_eq!(Locale::from_code("pt-BR"), Some(Locale::PtBr));
    assert_eq!(Locale::from_code("auto"), None);
    assert_eq!(Locale::from_code(""), None);
    assert_eq!(Locale::from_code("klingon"), None);
}

#[test]
fn a_language_without_a_catalogue_yet_reads_english() {
    // Named in a settings file but not translated: English is better than half a window.
    assert_eq!(resolve("ja"), Locale::Ja);
    assert_eq!(resolve("es"), Locale::Es);
    assert_eq!(resolve("pt-BR"), Locale::PtBr);
    assert_eq!(resolve("it"), Locale::En);
    assert_eq!(resolve("zh-Hant"), Locale::ZhHant);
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

#[test]
fn traditional_chinese_is_its_own_vocabulary_not_a_character_map() {
    // 檔案/資料夾/分頁/儲存/檢視/字型 are what a reader of 繁體中文 expects; a simplified string
    // passed through a character table gives 文件/文件夹/标签/保存 and reads wrong.
    assert_eq!(hant("menu-file").as_deref(), Some("檔案"));
    assert_eq!(hant("menu-file-open_folder").as_deref(), Some("開啟資料夾…"));
    assert_eq!(hant("menu-file-save").as_deref(), Some("儲存"));
    assert_eq!(hant("menu-view").as_deref(), Some("檢視"));
    assert_eq!(zh("menu-file").as_deref(), Some("文件"));
}

#[test]
fn every_shipped_menu_bar_has_room_in_the_smallest_window() {
    // The window can be 520 points wide; the logo and the chips at either end keep roughly 300
    // for the four titles. A language whose menu does not fit is a language whose last menu is
    // clipped, which no test would otherwise notice.
    for &locale in ALL {
        let mut total = 0.0_f32;
        with_locale(locale, || {
            let ctx = egui::Context::default();
            crate::app::fonts::install_fonts(&ctx, None);
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                for key in ["menu-outline", "menu-file", "menu-edit", "menu-view"] {
                    let text = t(key);
                    let galley = ui.ctx().fonts_mut(|fonts| {
                        fonts.layout(
                            text,
                            egui::FontId::proportional(13.0),
                            egui::Color32::WHITE,
                            15.0,
                        )
                    });
                    // The bar spaces its items; a title is read with breathing room around it.
                    total += galley.size().x + 24.0;
                }
            });
            out.textures_delta.clear();
        });
        assert!(total <= 300.0, "{:?} menu bar is {total:.1} pt wide", locale.code());
    }
}

#[test]
fn japanese_uses_its_own_words_for_the_things_a_menu_names() {
    assert_eq!(ja("menu-file").as_deref(), Some("ファイル"));
    assert_eq!(ja("menu-edit-undo").as_deref(), Some("元に戻す"));
    assert_eq!(ja("menu-file-save").as_deref(), Some("保存"));
    assert_eq!(ja("view-wrap").as_deref(), Some("折り返し"));
    assert_eq!(ja("status-unsaved").as_deref(), Some("未保存"));
    // Windows calls a read-only file 読み取り専用; a translation that says 読取専用 alone is a
    // machine's guess rather than the word the OS itself uses.
    assert_eq!(ja("status-read-only").as_deref(), Some("読み取り専用"));
}

#[test]
fn korean_uses_its_own_words_for_the_things_a_menu_names() {
    // The Korean Windows vocabulary, not a hanja transliteration: 줄 바꿈 for line wrapping,
    // 읽기 전용 for read-only, 항상 위에 for always-on-top.
    assert_eq!(ko("menu-file").as_deref(), Some("파일"));
    assert_eq!(ko("menu-edit-undo").as_deref(), Some("실행 취소"));
    assert_eq!(ko("menu-file-save_as").as_deref(), Some("다른 이름으로 저장…"));
    assert_eq!(ko("view-wrap").as_deref(), Some("줄 바꿈"));
    assert_eq!(ko("view-on-top").as_deref(), Some("항상 위에"));
    assert_eq!(ko("status-read-only").as_deref(), Some("읽기 전용"));
}

#[test]
fn german_uses_its_own_words_and_its_own_plurals() {
    // German Windows: Rückgängig, Zeilenumbruch, Schreibgeschützt, Speichern unter. The plural
    // is not decorative — "1 Meldung" and "3 Meldungen" are different words.
    assert_eq!(de("menu-file").as_deref(), Some("Datei"));
    assert_eq!(de("menu-edit-undo").as_deref(), Some("Rückgängig"));
    assert_eq!(de("menu-file-save_as").as_deref(), Some("Speichern unter…"));
    assert_eq!(de("view-wrap").as_deref(), Some("Zeilenumbruch"));
    assert_eq!(de("status-read-only").as_deref(), Some("Schreibgeschützt"));
    assert_eq!(plural(Locale::De, 1.0), "Meldungsverlauf · 1 Meldung");
    assert_eq!(plural(Locale::De, 3.0), "Meldungsverlauf · 3 Meldungen");
}

#[test]
fn french_uses_its_own_words_and_its_own_plurals() {
    // The Windows French vocabulary: « Renvoi à la ligne » for wrapping (not a literal translation
    // of "wrap"), « Lecture seule », « Enregistrer sous ». French has two plural categories and the
    // second word is a different word, not a suffix.
    assert_eq!(fr("menu-file").as_deref(), Some("Fichier"));
    assert_eq!(fr("menu-edit-undo").as_deref(), Some("Annuler"));
    assert_eq!(fr("menu-file-save_as").as_deref(), Some("Enregistrer sous…"));
    assert_eq!(fr("view-wrap").as_deref(), Some("Renvoi à la ligne"));
    assert_eq!(fr("status-read-only").as_deref(), Some("Lecture seule"));
    assert_eq!(plural(Locale::Fr, 1.0), "Journal des messages · 1 message");
    assert_eq!(plural(Locale::Fr, 3.0), "Journal des messages · 3 messages");
}

#[test]
fn spanish_uses_its_own_words_and_its_own_plurals() {
    // Windows Spanish: Archivo/Edición/Ver/Deshacer/Rehacer; wrapping is « Ajuste de línea ».
    assert_eq!(es("menu-file").as_deref(), Some("Archivo"));
    assert_eq!(es("menu-edit-undo").as_deref(), Some("Deshacer"));
    assert_eq!(es("menu-file-save_as").as_deref(), Some("Guardar como…"));
    assert_eq!(es("view-wrap").as_deref(), Some("Ajuste de línea"));
    assert_eq!(es("status-read-only").as_deref(), Some("Solo lectura"));
    assert_eq!(plural(Locale::Es, 1.0), "Registro de mensajes · 1 mensaje");
    assert_eq!(plural(Locale::Es, 3.0), "Registro de mensajes · 3 mensajes");
}

#[test]
fn brazilian_portuguese_uses_its_own_words_and_its_own_plurals() {
    // Windows pt-BR: Arquivo/Editar/Exibir/Desfazer/Refazer; Localizar for find, not "Encontrar".
    assert_eq!(pt_br("menu-file").as_deref(), Some("Arquivo"));
    assert_eq!(pt_br("menu-view").as_deref(), Some("Exibir"));
    assert_eq!(pt_br("menu-edit-find").as_deref(), Some("Localizar / Substituir"));
    assert_eq!(pt_br("view-wrap").as_deref(), Some("Quebra automática de linha"));
    assert_eq!(pt_br("status-read-only").as_deref(), Some("Somente leitura"));
    assert_eq!(plural(Locale::PtBr, 1.0), "Registro de mensagens · 1 mensagem");
    assert_eq!(plural(Locale::PtBr, 3.0), "Registro de mensagens · 3 mensagens");
}

#[test]
fn russian_uses_four_plural_forms_not_two() {
    // Russian is why the catalogue is Fluent: 1 сообщение, 2 сообщения, 5 сообщений. A two-form
    // catalogue cannot say "3 files" correctly in any of the Slavic languages.
    assert_eq!(ru("menu-file").as_deref(), Some("Файл"));
    assert_eq!(ru("menu-edit").as_deref(), Some("Правка"));
    assert_eq!(ru("view-wrap").as_deref(), Some("Перенос по словам"));
    assert_eq!(ru("status-read-only").as_deref(), Some("Только чтение"));
    assert_eq!(plural(Locale::Ru, 1.0), "Журнал сообщений · 1 сообщение");
    assert_eq!(plural(Locale::Ru, 2.0), "Журнал сообщений · 2 сообщения");
    assert_eq!(plural(Locale::Ru, 5.0), "Журнал сообщений · 5 сообщений");
    assert_eq!(plural(Locale::Ru, 21.0), "Журнал сообщений · 21 сообщение");
    assert_eq!(plural(Locale::Ru, 0.0), "Журнал сообщений · 0 сообщений");
}

#[test]
fn no_menu_row_is_wider_than_a_popup_may_be() {
    // The popup sizes to its widest row, so a language with longer words widens it. There is a
    // limit worth keeping: past 340 points a View menu covers the page it is drawn over.
    for &locale in ALL {
        let mut widest = (0.0_f32, String::new());
        with_locale(locale, || {
            let ctx = egui::Context::default();
            crate::app::fonts::install_fonts(&ctx, None);
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                for key in ids(locale) {
                    if !(key.starts_with("view-") || key.starts_with("menu-")) {
                        continue;
                    }
                    let text = t(&key);
                    if text.contains('{') || text.contains('$') {
                        continue;
                    }
                    let w = ui
                        .ctx()
                        .fonts_mut(|fonts| {
                            fonts.layout(
                                text.clone(),
                                egui::FontId::proportional(13.0),
                                egui::Color32::WHITE,
                                15.0,
                            )
                        })
                        .size()
                        .x;
                    // Row padding on both sides, plus the shortcut column.
                    if w + 72.0 > widest.0 {
                        widest = (w + 72.0, format!("{key} = {text}"));
                    }
                }
            });
            out.textures_delta.clear();
        });
        assert!(widest.0 <= 340.0, "{:?}: {} is {:.0} pt", locale.code(), widest.1, widest.0);
    }
}
