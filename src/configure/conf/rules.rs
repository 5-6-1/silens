//! Shape checks for attributes after all lines of a category have been collected.

use super::parse::Raw;
use super::syntax::{Base, parse_chords};
use super::*;

/// `.default` has to look like the value it stands in for. Choice names and shortcuts are
/// bare; editable text stays quoted, just like the base value.
pub(super) fn default_of(setting: &Setting, raw: &Raw) -> Result<String, String> {
    let parsed = raw.parsed.as_ref().map_err(Clone::clone)?;
    match (&setting.value, parsed) {
        (SettingValue::Bool(_), Base::Bool(value)) => Ok(value.to_string()),
        (SettingValue::Number(_), Base::Number(value)) => Ok(number_literal(*value)),
        (SettingValue::Text(_), Base::Quoted(value)) => Ok(value.clone()),
        (SettingValue::Choice(options), Base::Bare(value) | Base::Quoted(value)) => {
            if options.contains(value) {
                Ok(value.clone())
            } else {
                Err(format!("`{value}` is not an option of `{}`", setting.key))
            }
        }
        (SettingValue::Keys(_), Base::Bare(value)) => parse_chords(value)
            .map(|keys| keys.join(", "))
            .ok_or_else(|| format!("`{}` must be a shortcut", raw.key)),
        _ => Err(format!("`{}` does not have the same shape as its setting", raw.key)),
    }
}

pub(super) fn validate(setting: &Setting) -> Result<(), String> {
    if let Some(step) = setting.step
        && step <= 0.0
    {
        return Err(format!("`{}.step` must be greater than zero", setting.key));
    }
    if let SettingValue::Number(value) = setting.value {
        if let (Some(min), Some(max)) = (setting.min, setting.max)
            && min > max
        {
            return Err(format!("`{}.min` is greater than `.max`", setting.key));
        }
        if setting.min.is_some_and(|min| value < min) {
            return Err(format!("`{}` is below its minimum", setting.key));
        }
        if setting.max.is_some_and(|max| value > max) {
            return Err(format!("`{}` is above its maximum", setting.key));
        }
    }
    if setting.filter.is_some() && setting.pick != Some(Pick::File) {
        return Err(format!("`{}.filter` only applies together with `.pick = file`", setting.key));
    }
    if let SettingValue::Choice(options) = &setting.value
        && setting.now.as_ref().is_some_and(|now| !options.contains(now))
    {
        return Err(format!("`{}` is not one of its choices", setting.key));
    }
    if let Some(default) = setting.default()
        && matches!(setting.value, SettingValue::Number(_))
    {
        let fallback: f64 =
            default.parse().map_err(|_| format!("`{}.default` must be a number", setting.key))?;
        if setting.min.is_some_and(|min| fallback < min)
            || setting.max.is_some_and(|max| fallback > max)
        {
            return Err(format!("`{}.default` is outside its bounds", setting.key));
        }
    }
    Ok(())
}
