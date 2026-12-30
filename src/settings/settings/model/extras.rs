//! Dynamic sections written after the built-in settings fields.

use super::{Settings, choice, lsp, text};
use crate::configure::conf;

pub(super) fn write(settings: &Settings, out: &mut String) {
    out.push_str(&format!("\n[{}]\n", crate::i18n::t("settings-group-configuration")));
    if !settings.mount.is_empty() {
        text(out, "mount", &settings.mount.join(", "));
    }
    for (name, values) in &settings.typography {
        text(out, &format!("typography.{name}"), values);
    }
    for (suffix, language) in &settings.syntax {
        text(out, &format!("syntax.{suffix}"), language);
    }
    for (suffix, name) in &settings.config_for {
        let Some(index) = crate::configure::handler_by_name(name) else {
            continue;
        };
        let name = crate::configure::CONFIGURES[index].name();
        let handlers = crate::configure::handler_names(Some(suffix));
        if !handlers.iter().any(|handler| handler == name) {
            continue;
        }
        // A file's configuration is a value with a finite set of choices, just like the theme.
        // Write it as one so the document renderer does not have to recognise the key.
        choice(out, &format!("config_for.{suffix}"), &handlers, name);
    }
    for (suffix, values) in &settings.rule {
        for (field, value) in values {
            out.push_str(&format!(
                "rule.{suffix}.{field} = {}\n",
                conf::number_literal(f64::from(*value))
            ));
        }
    }
    lsp::render(settings, out);
}
