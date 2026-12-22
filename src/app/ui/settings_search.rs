//! Which settings group a field belongs to, and what a search reaches first.

use crate::settings::settings::fields::{self, FieldId};
use crate::*;

pub(crate) const GROUPS: [&str; 4] = fields::GROUPS;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Hit {
    Field(FieldId),
    KeyMode,
    Parameter(usize, &'static str),
}

/// The first row a search reaches, in the same order the page draws them.
pub(crate) fn first_hit(query: &str) -> Option<Hit> {
    let query = query.to_lowercase();
    if query.is_empty() {
        return None;
    }
    let contains = |text: &str| text.to_lowercase().contains(&query);
    for group in GROUPS {
        for field in fields::ALL.iter().filter(|field| group_of(field.id) == group) {
            if contains(field.key) || contains(&i18n::t(field.label_key())) {
                return Some(Hit::Field(field.id));
            }
        }
        if group == "settings-group-keys" && (contains("key") || contains(&i18n::t("view-keymode")))
        {
            return Some(Hit::KeyMode);
        }
    }
    for (index, parameters) in super::settings_config::extra_parameters() {
        for parameter in parameters {
            if contains(parameter.key) || contains(&i18n::t(parameter.label)) {
                return Some(Hit::Parameter(index, parameter.key));
            }
        }
    }
    None
}

pub(crate) use fields::group_of;
