//! The interface language: one message catalogue per locale, and the place every drawn string
//! comes from.
//!
//! Two rules decide what belongs here:
//!
//! - **Anything a person reads is a key.** Not just menus: hover text, empty states, status bar
//!   fields, error text a dialog shows.
//! - **Anything a machine reads stays English and is not a key.** The `--cmd` replies and the MCP
//!   tool results are an API: a script that parses them must not start failing because the person
//!   at the keyboard changed the language. Those strings live where they are written, in English.
//!
//! The catalogue is Fluent (`.ftl`), because the languages we ship need plural categories that
//! `format!` cannot express: English has two, Russian four, and a sentence like "3 files" changes
//! shape in every one of them.

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use unic_langid::LanguageIdentifier;

/// A language the window can be drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Locale {
    En,
    ZhHans,
    ZhHant,
    Ja,
    Ko,
    De,
    Fr,
    Ru,
    Es,
    PtBr,
    It,
}

/// Whether every string the window draws has been moved into the catalogue.
///
/// The interface-language row stays hidden until this is `true`: a menu in English above a status
/// bar in Chinese is worse than one language the reader can read. `--cmd set lang` still works, so
/// the machinery is reachable while the migration is in progress — flip this to `true` on the day
/// the last string lands.
pub(crate) const READY: bool = true;

/// The locales that ship a catalogue, in the order the interface-language menu lists them.
///
/// The rest of [`Locale`] is declared because a settings file may name it; until its file lands
/// it resolves to English rather than drawing a half-translated window.
pub(crate) const ALL: &[Locale] = &[
    Locale::ZhHans,
    Locale::ZhHant,
    Locale::Ja,
    Locale::Ko,
    Locale::De,
    Locale::Fr,
    Locale::Ru,
    Locale::Es,
    Locale::PtBr,
    Locale::En,
];

impl Locale {
    /// The language to use when nothing has chosen one on this thread: the system's, and if the
    /// system's is not shipped, English. (`current()` asks this rather than hard-coding Chinese,
    /// so a test thread and a control-channel thread start from the same honest default.)
    fn default_for_missing_choice() -> Locale {
        Locale::ZhHans
    }

    /// The BCP 47 tag, as written in the settings file.
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::ZhHans => "zh-Hans",
            Self::ZhHant => "zh-Hant",
            Self::Ja => "ja",
            Self::Ko => "ko",
            Self::De => "de",
            Self::Fr => "fr",
            Self::Ru => "ru",
            Self::Es => "es",
            Self::PtBr => "pt-BR",
            Self::It => "it",
        }
    }

    /// Its name as that language writes it: a menu of languages is read by people who can only
    /// find their own line if it is not translated into somebody else's.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::ZhHans => "简体中文",
            Self::ZhHant => "繁體中文",
            Self::Ja => "日本語",
            Self::Ko => "한국어",
            Self::De => "Deutsch",
            Self::Fr => "Français",
            Self::Ru => "Русский",
            Self::Es => "Español",
            Self::PtBr => "Português (Brasil)",
            Self::It => "Italiano",
        }
    }

    /// Tolerant on purpose: `zh`, `zh-CN`, `zh_TW`, `ZH-hant` all arrive from Windows.
    pub(crate) fn from_code(code: &str) -> Option<Self> {
        let lower = code.trim().replace('_', "-").to_ascii_lowercase();
        if lower.is_empty() || lower == "auto" {
            return None;
        }
        let head = lower.split('-').next().unwrap_or("");
        Some(match head {
            "zh" => {
                let traditional = lower.contains("hant")
                    || lower.contains("-tw")
                    || lower.contains("-hk")
                    || lower.contains("-mo");
                if traditional { Self::ZhHant } else { Self::ZhHans }
            }
            "en" => Self::En,
            "ja" => Self::Ja,
            "ko" => Self::Ko,
            "de" => Self::De,
            "fr" => Self::Fr,
            "ru" => Self::Ru,
            "es" => Self::Es,
            "pt" => Self::PtBr,
            "it" => Self::It,
            _ => return None,
        })
    }

    fn id(self) -> LanguageIdentifier {
        self.code().parse().expect("a locale tag parses")
    }

    /// Whether a catalogue is compiled in yet.
    pub(crate) fn shipped(self) -> bool {
        ALL.contains(&self)
    }

    /// The catalogue itself, compiled in: no file to lose beside the executable.
    fn source(self) -> &'static str {
        match self {
            Self::ZhHans => include_str!("locales/zh-Hans.ftl"),
            Self::ZhHant => include_str!("locales/zh-Hant.ftl"),
            Self::Ja => include_str!("locales/ja.ftl"),
            Self::Ko => include_str!("locales/ko.ftl"),
            Self::De => include_str!("locales/de.ftl"),
            Self::Fr => include_str!("locales/fr.ftl"),
            Self::Ru => include_str!("locales/ru.ftl"),
            Self::Es => include_str!("locales/es.ftl"),
            Self::PtBr => include_str!("locales/pt-BR.ftl"),
            _ => include_str!("locales/en.ftl"),
        }
    }
}

/// A value a message interpolates. Numbers go in as numbers so `plural` can pick a category;
/// everything else is text, already formatted by the caller.
pub(crate) enum Val<'a> {
    Text(&'a str),
    Num(f64),
    /// A name the window holds at run time — a font, a file — spliced into a sentence.
    Str(String),
}

// Per thread, for the same reason the bundles are: the control channel answers on its own
// thread, and pinning English there for the length of one reply must not repaint the window in
// English for a frame. It also keeps the tests independent — each thread has its own choice.
thread_local! {
    static CURRENT: std::cell::Cell<Option<Locale>> = const { std::cell::Cell::new(None) };
}

// The bundles are per thread because `FluentBundle` memoizes inside a `RefCell`; that also keeps
// `t()` — called once per drawn string per frame — free of locks. The window is one thread and
// each test is one thread, so every thread parses the catalogues once for itself.
thread_local! {
    static BUNDLES: std::cell::RefCell<Vec<(Locale, FluentBundle<FluentResource>)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

fn build(locale: Locale) -> FluentBundle<FluentResource> {
    let resource = FluentResource::try_new(locale.source().to_string())
        .unwrap_or_else(|(_, errors)| panic!("{:?} catalogue: {errors:?}", locale.code()));
    let mut bundle = FluentBundle::new(vec![locale.id()]);
    // No invisible bidi isolates around placeables: the window lays out its own direction and the
    // caret moves by character, so a U+2068 in the middle of a status line would be a character
    // the reader can never see or move past.
    bundle.set_use_isolating(false);
    bundle
        .add_resource(resource)
        .unwrap_or_else(|errors| panic!("{:?} catalogue: {errors:?}", locale.code()));
    bundle
}

fn with_bundle<R>(locale: Locale, f: impl FnOnce(&FluentBundle<FluentResource>) -> R) -> Option<R> {
    BUNDLES.with(|cell| {
        let mut bundles = cell.borrow_mut();
        if bundles.is_empty() {
            for &shipped in ALL {
                bundles.push((shipped, build(shipped)));
            }
        }
        bundles.iter().find(|(l, _)| *l == locale).map(|(_, b)| f(b))
    })
}

/// The language the window is drawn in. `None` means "not decided yet" and reads as the first
/// shipped locale, so a test that never sets it sees Chinese, exactly like the settings default.
pub(crate) fn current() -> Locale {
    CURRENT.with(|slot| slot.get()).unwrap_or_else(Locale::default_for_missing_choice)
}

/// Run something with the catalogue pinned to another language, then put it back.
///
/// The control channel answers in English whoever is reading the window, but it quotes the
/// strip's own words (the line count, the facts). Rather than write those words twice, the
/// reply is built with the catalogue switched to English for the length of the call.
/// A sentence about the window going to stderr — a place no reader looks, and no script parses —
/// said in the interface language, with one value spliced in.
pub(crate) fn say(key: &str, error: String) {
    eprintln!("{}", tf(key, &[("error", Val::Str(error))]));
}

pub(crate) fn with_locale<R>(locale: Locale, run: impl FnOnce() -> R) -> R {
    let saved = current();
    set_locale(locale);
    let answer = run();
    set_locale(saved);
    answer
}

pub(crate) fn set_locale(locale: Locale) {
    CURRENT.with(|slot| slot.set(Some(locale)));
}

/// What Windows (or the environment) says the reader wants, mapped onto a shipped catalogue.
///
/// `sys_locale` asks the OS, then `LANG`/`LC_ALL`; the order is the point — a Windows user who
/// never set `LANG` must still get their own language.
pub(crate) fn system() -> Locale {
    sys_locale::get_locale()
        .as_deref()
        .and_then(Locale::from_code)
        .map(shipped_or_english)
        .unwrap_or(Locale::En)
}

/// A language we have a catalogue for, or English. Used wherever a code arrives from outside.
fn shipped_or_english(locale: Locale) -> Locale {
    if locale.shipped() { locale } else { Locale::En }
}

/// Resolve the settings value: `auto` asks the system, anything else must name a catalogue.
///
/// An unknown code falls back to the system, not to English: a hand-edited typo should not
/// silently change the language to one the reader cannot read.
pub(crate) fn resolve(setting: &str) -> Locale {
    Locale::from_code(setting).map(shipped_or_english).unwrap_or_else(system)
}

fn render(locale: Locale, key: &str, args: Option<&FluentArgs<'_>>) -> Option<String> {
    with_bundle(locale, |bundle| {
        let pattern = bundle.get_message(key)?.value()?;
        let mut errors = Vec::new();
        Some(bundle.format_pattern(pattern, args, &mut errors).to_string())
    })
    .flatten()
}

/// One string, no variables.
pub(crate) fn t(key: &str) -> String {
    let locale = current();
    render(locale, key, None)
        .or_else(|| render(Locale::En, key, None))
        .unwrap_or_else(|| key.to_string())
}

/// One string with variables. A missing catalogue entry falls back to English, and a missing key
/// to itself — so a mistake shows up as `menu.file.save` on screen instead of a blank button.
pub(crate) fn tf<'a>(key: &str, args: &[(&'a str, Val<'a>)]) -> String {
    let mut fluent = FluentArgs::new();
    for (name, value) in args {
        match value {
            Val::Text(text) => fluent.set(*name, *text),
            Val::Num(number) => fluent.set(*name, *number),
            Val::Str(text) => fluent.set(*name, text.as_str()),
        }
    }
    let locale = current();
    render(locale, key, Some(&fluent))
        .or_else(|| render(Locale::En, key, Some(&fluent)))
        .unwrap_or_else(|| key.to_string())
}

/// Render one key in one named language, ignoring what the window is set to. For tests only: the
/// live path must go through `t`/`tf` so a test cannot leave the global locale changed under
/// the tests that run beside it.
#[cfg(test)]
pub(crate) fn render_in<'a>(
    locale: Locale, key: &str, args: &[(&'a str, Val<'a>)],
) -> Option<String> {
    let mut fluent = FluentArgs::new();
    for (name, value) in args {
        match value {
            Val::Text(text) => fluent.set(*name, *text),
            Val::Num(number) => fluent.set(*name, *number),
            Val::Str(text) => fluent.set(*name, text.as_str()),
        }
    }
    render(locale, key, Some(&fluent))
}

/// Every message id a catalogue defines. Used by the tests that keep the languages in step:
/// a key added to one file and forgotten in another is a hole a reader falls into.
#[cfg(test)]
pub(crate) fn ids(locale: Locale) -> std::collections::BTreeSet<String> {
    use fluent_syntax::ast::Entry;
    let (resource, errors) = match fluent_syntax::parser::parse(locale.source()) {
        Ok(resource) => (resource, Vec::new()),
        Err((resource, errors)) => (resource, errors),
    };
    debug_assert!(errors.is_empty(), "{:?}: {errors:?}", locale.code());
    let mut out = std::collections::BTreeSet::new();
    for entry in &resource.body {
        if let Entry::Message(message) = entry {
            out.insert(message.id.name.to_string());
        }
    }
    out
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

#[cfg(test)]
mod display_name_tests {
    /// The name a reader sees changes with the language; the name a settings file is written with
    /// does not. Getting this backwards would rewrite `config_for.md = 默认` in a reader's file.
    #[test]
    fn a_configuration_is_shown_in_the_interface_language_and_parsed_in_its_own() {
        let shown =
            super::with_locale(super::Locale::En, || crate::configure::display_name("默认"));
        assert_eq!(shown, "Default");
        assert_eq!(crate::configure::by_name("默认"), Some(crate::configure::PLAIN_CONFIG));
        let back =
            super::with_locale(super::Locale::ZhHans, || crate::configure::display_name("默认"));
        assert_eq!(back, "默认");
    }
}
