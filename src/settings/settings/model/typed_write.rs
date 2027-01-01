//! Writing the typed settings document: built-in fields with their explanations, the shortcut
//! list, the language-service section and the guidance at the end.

use super::super::fields::{self, FieldId};
use super::super::{Settings, notes};
use super::extras;
use super::shortcuts;
use crate::configure::conf::{self, TYPED_HEADER as HEADER};

pub(crate) fn text(out: &mut String, key: &str, value: &str) {
    out.push_str(&format!("{key} = {}\n", conf::quote(value)));
}

pub(crate) fn choice(out: &mut String, key: &str, fixed: &[String], current: &str) {
    let mut options = fixed.to_vec();
    if !options.iter().any(|option| option == current) {
        options.push(current.to_owned());
    }
    let list: Vec<String> = options.iter().map(|option| conf::quote(option)).collect();
    out.push_str(&format!("{key} = [{}]\n{key}.now = {}\n", list.join(", "), conf::quote(current)));
}

fn rendered(settings: &Settings, keep: impl Fn(FieldId) -> bool) -> String {
    let mut out = String::from(HEADER);
    for (index, group) in fields::GROUPS.iter().enumerate() {
        let mine = || {
            fields::ALL
                .iter()
                .filter(|field| fields::group_of(field.id) == *group && keep(field.id))
        };
        // The keyboard group keeps its note even before the new action-name keys own fields.
        if !mine().any(|_| true) && *group != fields::GROUPS[3] {
            continue;
        }
        out.push_str(&format!("\n\n[{}]\n", crate::i18n::t(group)));
        notes::write(&mut out, index);
        for field in mine() {
            fields::write_line(field, settings, &mut out);
            fields::write_hints(field, &mut out);
            if field.id == FieldId::Renderer && settings.software_adapter {
                text(&mut out, "adapter", "software");
            }
        }
        if *group == fields::GROUPS[3] {
            shortcuts::write(&mut out, settings);
            let modes = ["normal", "helix"].map(str::to_owned).to_vec();
            let current = match settings.key_mode {
                crate::settings::KeyMode::Normal => "normal",
                crate::settings::KeyMode::Helix => "helix",
            };
            choice(&mut out, "key.mode", &modes, current);
            out.push_str(&format!(
                "key.mode.hint = {}\n",
                conf::quote(&crate::i18n::t("settings-hint-key_mode"))
            ));
        }
    }
    extras::write(settings, &mut out);
    notes::write_guide(&mut out);
    out
}

/// Every built-in field (tests, diagnostics and the in-memory view of the whole configuration).
pub(crate) fn render(settings: &Settings) -> String {
    rendered(settings, |_| true)
}

/// Only the fields a settings draft owns; the immediate view state has its own file.
pub(crate) fn render_settings(settings: &Settings) -> String {
    rendered(settings, |id| !fields::immediate(id))
}
