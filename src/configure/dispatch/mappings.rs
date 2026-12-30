//! User mappings: which built-in configuration a suffix opens with, and its parameters.
//!
//! The file is deliberately *not* TOML: a small, line-oriented user syntax handles these mappings
//! without another dependency. It is independent of the typed settings document:
//!
//! ```text
//! # 后缀.engine = 配置名      （必填，必须是一个内置配置）
//! log.engine = 纯文本
//! log.size = 14
//! log.wrap = 1
//! ```
//!
//! An unknown engine is dropped and reported, never guessed: silently picking a configuration
//! would make a typo look like a working mapping. Parameters must be declared by the chosen
//! configuration; window preferences such as wrapping are not per-configuration parameters.

use std::collections::BTreeMap;

use super::{CONFIGURES, ParameterValues};

/// One suffix's configuration and parameter values.
#[derive(Clone, Debug)]
pub(crate) struct Mapping {
    /// Index into [`CONFIGURES`].
    pub(crate) engine: usize,
    pub(crate) values: ParameterValues,
}

/// Every mapping the user configured, plus what went wrong while reading them.
#[derive(Clone, Debug, Default)]
pub(crate) struct Mappings {
    entries: BTreeMap<String, Mapping>,
    warnings: Vec<String>,
}

impl Mappings {
    /// Parse a mappings file. Nothing here fails hard: a bad line becomes a warning, so one typo
    /// does not cost the reader every other mapping.
    pub(crate) fn parse(text: &str) -> Self {
        let mut engines: BTreeMap<String, String> = BTreeMap::new();
        let mut values: BTreeMap<String, Vec<(String, f32)>> = BTreeMap::new();
        let mut warnings = Vec::new();

        for (number, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                warnings.push(format!("line {} has no `=`: {line}", number + 1));
                continue;
            };
            let (suffix, field) = match key.trim().split_once('.') {
                Some(parts) => parts,
                None => {
                    warnings.push(format!(
                        "line {} is missing the `suffix.` prefix: {line}",
                        number + 1
                    ));
                    continue;
                }
            };
            let (suffix, field, value) = (suffix.trim(), field.trim(), value.trim());
            if field == "engine" {
                if engines.insert(suffix.to_owned(), value.to_owned()).is_some() {
                    warnings.push(format!("suffix `{suffix}` sets engine twice; the first wins"));
                }
            } else {
                match value.parse::<f32>() {
                    Ok(number) => values
                        .entry(suffix.to_owned())
                        .or_default()
                        .push((field.to_owned(), number)),
                    Err(_) => {
                        warnings
                            .push(format!("suffix `{suffix}`: `{field}` is not a number: {value}"));
                    }
                }
            }
        }

        let mut entries = BTreeMap::new();
        for (suffix, name) in engines {
            // The HTML renderer is gone: `.html` now opens as highlighted source, so a mapping
            // written for the old engine keeps working instead of turning into a warning.
            let name = match name.as_str() {
                // .html has no renderer here (no native CSS layout), so it opens as source; and the two
                // names the text side used to have both mean the one configuration it has now.
                "Html" | "html" | "HTML" => "默认".to_owned(),
                "纯文本" | "高亮" => "默认".to_owned(),
                _ => name,
            };
            let Some(engine) = CONFIGURES.iter().position(|configure| configure.name() == name)
            else {
                warnings
                    .push(format!("unknown configuration `{name}` (suffix `{suffix}`); ignored"));
                continue;
            };
            if !CONFIGURES[engine].admits(Some(suffix.as_str())) {
                warnings.push(format!(
                    "configuration `{name}` does not handle `{suffix}`; suffix `{suffix}` ignored"
                ));
                continue;
            }
            let raw = values.remove(&suffix).unwrap_or_default();
            let declared = CONFIGURES[engine].parameters();
            let mut bound = ParameterValues::new();
            for (key, value) in raw {
                // Parameter keys are `&'static str` in the registry, so a mapping may only
                // name parameters its engine actually declares.
                match declared.iter().find(|parameter| parameter.key == key) {
                    Some(_) if key == super::READONLY_PARAMETER.key => {
                        warnings.push(format!(
                            "suffix `{suffix}`: `readonly` is a per-file choice, not a mapping parameter"
                        ));
                    }
                    Some(_) if key == super::HELIX_PARAMETER.key => {
                        warnings.push(format!(
                            "suffix `{suffix}`: `helix` is a window choice, not a mapping parameter"
                        ));
                    }
                    Some(parameter) => {
                        bound.insert(parameter.key, value);
                    }
                    None => {
                        let known: Vec<&str> =
                            declared.iter().map(|parameter| parameter.key).collect();
                        warnings.push(format!(
                            "suffix `{suffix}`: `{key}` is not a parameter of {} (available: {})",
                            CONFIGURES[engine].name(),
                            known.join(", ")
                        ));
                    }
                }
            }
            entries.insert(suffix, Mapping { engine, values: bound });
        }
        for suffix in values.keys() {
            warnings.push(format!("suffix `{suffix}` has no engine; parameters ignored"));
        }

        Self { entries, warnings }
    }

    /// The mapping for a suffix, if the user configured one.
    pub(crate) fn get(&self, suffix: Option<&str>) -> Option<&Mapping> {
        self.entries.get(suffix?)
    }

    /// Messages worth showing the reader once, at startup.
    pub(crate) fn warnings(&self) -> &[String] {
        &self.warnings
    }

    /// Whether a configuration presents this suffix, counting the user's mappings.
    ///
    /// Without this a mapped suffix would resolve to the mapped engine for its *default* and
    /// then vanish from the configuration menu, which is the one place it has to appear.
    pub(crate) fn admits(&self, index: usize, suffix: Option<&str>) -> bool {
        CONFIGURES[index].admits(suffix) || self.get(suffix).is_some_and(|map| map.engine == index)
    }

    /// Every mapping, for seeding the configuration table at startup.
    pub(crate) fn iter(&self) -> impl Iterator<Item = &Mapping> {
        self.entries.values()
    }

    /// How many suffixes are mapped.
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_suffix_maps_to_a_built_in_configuration() {
        let maps = Mappings::parse("log.engine = 纯文本\nlog.size = 14\n");
        let map = maps.get(Some("log")).expect("log is mapped");
        assert_eq!(CONFIGURES[map.engine].name(), "默认");
        assert_eq!(map.values.get("size"), Some(&14.0));
        assert!(maps.warnings().is_empty(), "{:?}", maps.warnings());
    }

    #[test]
    fn an_unknown_engine_is_reported_and_dropped() {
        let maps = Mappings::parse("log.engine = 不存在的配置\n");
        assert!(maps.get(Some("log")).is_none());
        assert!(maps.warnings()[0].contains("unknown configuration"), "{:?}", maps.warnings());
    }

    #[test]
    fn a_retired_html_mapping_resolves_to_the_source_side() {
        // `.html` used to have a renderer of its own; the mapping files written for it must keep
        // working, so the old name resolves to the configuration that admits html now.
        let parsed = Mappings::parse("html.engine = Html\n");
        assert_eq!(parsed.len(), 1, "the mapping survived");
        assert!(
            parsed.warnings().is_empty(),
            "no warning for a retired name: {:?}",
            parsed.warnings()
        );
    }

    #[test]
    fn a_mapped_suffix_is_offered_by_its_engine() {
        // 高亮 was merged into 默认; a mapping that still says 高亮 must keep working.
        let maps = Mappings::parse("toml.engine = 高亮\n");
        let index =
            CONFIGURES.iter().position(|configure| configure.name() == "默认").expect("默认");
        assert!(maps.admits(index, Some("toml")));
        // 默认 admits every document (it is the fallback), so a mapping for one suffix does not
        // narrow it — the mapping's job is to name the engine, not to gate the suffix.
        assert!(maps.admits(index, Some("nothing-here")));
    }

    #[test]
    fn a_bad_parameter_does_not_cost_the_rest_of_the_file() {
        let maps = Mappings::parse("log.engine = 纯文本\nlog.size = big\nlog.font = 2\n");
        let map = maps.get(Some("log")).expect("the engine still applies");
        assert_eq!(map.values.get("font"), Some(&2.0));
        assert!(maps.warnings()[0].contains("not a number"));
    }

    #[test]
    fn a_parameter_the_engine_does_not_declare_is_reported() {
        let maps = Mappings::parse("log.engine = 纯文本\nlog.nonsense = 3\n");
        let map = maps.get(Some("log")).expect("the engine still applies");
        assert!(map.values.is_empty());
        assert!(maps.warnings()[0].contains("not a parameter"), "{:?}", maps.warnings());
    }

    #[test]
    fn readonly_is_a_per_file_choice_not_a_mapping_parameter() {
        let maps = Mappings::parse("log.engine = 纯文本\nlog.readonly = 1\nlog.size = 14\n");
        let map = maps.get(Some("log")).expect("log is mapped");
        assert_eq!(map.values.get("size"), Some(&14.0), "a real parameter still applies");
        assert!(!map.values.contains_key("readonly"), "readonly never enters the shared table");
        assert!(maps.warnings()[0].contains("per-file choice"), "{:?}", maps.warnings());
    }

    #[test]
    fn parameters_without_an_engine_are_reported() {
        let maps = Mappings::parse("log.size = 14\n");
        assert_eq!(maps.len(), 0);
        assert!(maps.warnings()[0].contains("no engine"), "{:?}", maps.warnings());
    }

    #[test]
    fn comments_and_blank_lines_are_ignored() {
        let maps = Mappings::parse("# 注释\n\nlog.engine = 纯文本\n");
        assert_eq!(maps.len(), 1);
        assert!(maps.warnings().is_empty());
    }

    #[test]
    fn the_settings_form_is_a_conf_renderer_not_a_suffix_wildcard() {
        let maps = Mappings::parse("conf.engine = 设置\nmarkdown.engine = 设置\n");
        assert_eq!(maps.len(), 1);
        assert_eq!(
            maps.get(Some("conf")).map(|map| map.engine),
            Some(crate::configure::SETTINGS_CONFIG)
        );
        assert!(maps.get(Some("markdown")).is_none());
        assert_eq!(
            crate::configure::handler_by_name("设置"),
            Some(crate::configure::SETTINGS_CONFIG)
        );
        assert!(crate::configure::handler_names(Some("conf")).iter().any(|name| name == "设置"));
        assert_eq!(maps.warnings().len(), 1, "{:?}", maps.warnings());
        assert!(maps.warnings()[0].contains("does not handle"), "{:?}", maps.warnings());
    }
}
