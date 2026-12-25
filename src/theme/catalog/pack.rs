//! A pack is one file that carries a profile and the grammar files that go with it.
//!
//! Importing writes the files it carries into the reader's own folders and keeps the pack itself
//! as the record: what the pack put on disk is exactly what removing it takes away.

use crate::i18n::{self, Val};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A pack, as it is written down in a `.justopen-pack` file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Pack {
    pub name: String,
    pub about: String,
    /// `<file name>.conf` → the text of that profile.
    pub profiles: BTreeMap<String, String>,
    /// `<file name>.sublime-syntax` → the text of that grammar.
    pub syntaxes: BTreeMap<String, String>,
}

impl Pack {
    fn files(&self) -> impl Iterator<Item = (&str, &str, &str)> {
        let profiles =
            self.profiles.iter().map(|(file, body)| ("profiles", file.as_str(), body.as_str()));
        let syntaxes =
            self.syntaxes.iter().map(|(file, body)| ("syntaxes", file.as_str(), body.as_str()));
        profiles.chain(syntaxes)
    }
}

/// Read a pack from its file text.
pub(crate) fn parse(text: &str) -> Result<Pack, String> {
    let json: serde_json::Value = serde_json::from_str(text)
        .map_err(|error| i18n::tf("pack-bad-json", &[("error", Val::Str(error.to_string()))]))?;
    let object = json.as_object().ok_or_else(|| i18n::t("pack-not-object"))?;
    let name =
        object.get("name").and_then(|value| value.as_str()).unwrap_or_default().trim().to_owned();
    if name.is_empty() {
        return Err(i18n::t("pack-needs-name"));
    }
    let about = object.get("about").and_then(|value| value.as_str()).unwrap_or_default().to_owned();
    let mut pack = Pack { name, about, profiles: BTreeMap::new(), syntaxes: BTreeMap::new() };
    for (field, into) in [("profiles", &mut pack.profiles), ("syntaxes", &mut pack.syntaxes)] {
        let Some(table) = object.get(field) else {
            continue;
        };
        let table = table.as_object().ok_or_else(|| {
            i18n::tf("pack-field-object", &[("field", Val::Str((*field).to_owned()))])
        })?;
        for (file, body) in table {
            let body = body.as_str().ok_or_else(|| {
                i18n::tf(
                    "pack-field-text",
                    &[("field", Val::Str((*field).to_owned())), ("file", Val::Str(file.clone()))],
                )
            })?;
            into.insert(file.clone(), body.to_owned());
        }
    }
    Ok(pack)
}

/// Write a pack back out, with the same shape `parse` reads.
#[cfg(test)]
pub(crate) fn text(pack: &Pack) -> String {
    let mut json = serde_json::Map::new();
    json.insert("name".to_owned(), pack.name.clone().into());
    if !pack.about.is_empty() {
        json.insert("about".to_owned(), pack.about.clone().into());
    }
    for (field, table) in [("profiles", &pack.profiles), ("syntaxes", &pack.syntaxes)] {
        if table.is_empty() {
            continue;
        }
        let mut object = serde_json::Map::new();
        for (file, body) in table {
            object.insert(file.clone(), body.clone().into());
        }
        json.insert(field.to_owned(), object.into());
    }
    let value = serde_json::Value::Object(json);
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    text.push('\n');
    text
}

/// Where the reader's own files live: profiles, syntaxes, and the packs that put them there.
pub(crate) fn root() -> Option<PathBuf> {
    Some(crate::settings::path()?.parent()?.to_path_buf())
}

fn manifests() -> Option<PathBuf> {
    Some(root()?.join("manifests"))
}

fn manifest_of(name: &str) -> Option<PathBuf> {
    Some(manifests()?.join(format!("{name}.justopen-pack")))
}

/// Every pack this application imported, newest name order.
pub(crate) fn installed() -> Vec<Pack> {
    let Some(dir) = manifests() else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut packs: Vec<Pack> = entries
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "justopen-pack"))
        .filter_map(|entry| std::fs::read_to_string(entry.path()).ok())
        .filter_map(|text| parse(&text).ok())
        .collect();
    packs.sort_by(|left, right| left.name.cmp(&right.name));
    packs
}

/// Import a pack: its files land in the reader's folders, and the pack itself becomes the record.
pub(crate) fn import(from: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(from)
        .map_err(|error| i18n::tf("pack-unreadable", &[("error", Val::Str(error.to_string()))]))?;
    let pack = parse(&text)?;
    let root = root().ok_or_else(|| i18n::t("pack-no-root"))?;
    for (folder, file, _) in pack.files() {
        if shipped(folder, file) {
            return Err(i18n::tf("pack-shipped", &[("file", Val::Str(file.to_owned()))]));
        }
    }
    for (folder, file, body) in pack.files() {
        let dir = root.join(folder);
        std::fs::create_dir_all(&dir).map_err(|error| {
            i18n::tf(
                "pack-cannot-create",
                &[("folder", Val::Str(folder.to_owned())), ("error", Val::Str(error.to_string()))],
            )
        })?;
        std::fs::write(dir.join(file), body).map_err(|error| {
            i18n::tf(
                "pack-cannot-write",
                &[("file", Val::Str(file.to_owned())), ("error", Val::Str(error.to_string()))],
            )
        })?;
    }
    let dir = root.join("manifests");
    std::fs::create_dir_all(&dir).map_err(|error| {
        i18n::tf(
            "pack-cannot-create",
            &[("folder", Val::Str("manifests".to_owned())), ("error", Val::Str(error.to_string()))],
        )
    })?;
    std::fs::write(dir.join(format!("{}.justopen-pack", pack.name)), text).map_err(|error| {
        i18n::tf("pack-cannot-record", &[("error", Val::Str(error.to_string()))])
    })?;
    Ok(i18n::tf(
        "pack-imported",
        &[
            ("name", Val::Str(pack.name.clone())),
            ("presets", Val::Num(pack.profiles.len() as f64)),
            ("syntaxes", Val::Num(pack.syntaxes.len() as f64)),
        ],
    ))
}

/// Copy an imported pack back out, so it can be handed to somebody else.
pub(crate) fn export(name: &str, to: &Path) -> Result<String, String> {
    let path = manifest_of(name).ok_or_else(|| i18n::t("pack-no-root"))?;
    let text = std::fs::read_to_string(&path)
        .map_err(|_| i18n::tf("pack-missing", &[("name", Val::Str(name.to_owned()))]))?;
    std::fs::write(to, text).map_err(|error| {
        i18n::tf(
            "pack-cannot-write-to",
            &[("path", Val::Str(to.display().to_string())), ("error", Val::Str(error.to_string()))],
        )
    })?;
    Ok(format!("exported {name} to {}", to.display()))
}

/// Remove a pack and exactly the files it put on disk.
pub(crate) fn remove(name: &str) -> Result<String, String> {
    let path = manifest_of(name).ok_or_else(|| i18n::t("pack-no-root"))?;
    let text = std::fs::read_to_string(&path)
        .map_err(|_| i18n::tf("pack-missing", &[("name", Val::Str(name.to_owned()))]))?;
    let pack = parse(&text)?;
    let Some(root) = root() else {
        return Err(i18n::t("pack-no-root"));
    };
    for (folder, file, _) in pack.files() {
        let _ = std::fs::remove_file(root.join(folder).join(file));
    }
    std::fs::remove_file(&path).map_err(|error| {
        i18n::tf("pack-cannot-delete", &[("error", Val::Str(error.to_string()))])
    })?;
    Ok(format!("removed {}", pack.name))
}

/// Is this file one the program itself brought? Then a pack may not write over it, and removing
/// a pack must not delete it.
fn shipped(folder: &str, file: &str) -> bool {
    let Some(exe) =
        std::env::current_exe().ok().and_then(|path| path.parent().map(Path::to_path_buf))
    else {
        return false;
    };
    let dir = match folder {
        "profiles" => "packs",
        other => other,
    };
    exe.join(dir).join(file).exists()
}

/// One line per imported pack: `name\tabout\tN presets, M syntaxes`, each ending in a newline.
pub(crate) fn report() -> String {
    let packs = installed();
    if packs.is_empty() {
        return "0\tno imported packs\n".to_owned();
    }
    packs
        .iter()
        .map(|pack| {
            let about = if pack.about.is_empty() { "—" } else { pack.about.as_str() };
            format!(
                "{}\t{}\t{} presets, {} syntaxes\n",
                pack.name,
                about,
                pack.profiles.len(),
                pack.syntaxes.len()
            )
        })
        .collect::<Vec<_>>()
        .join("")
}

#[cfg(test)]
#[path = "pack_tests.rs"]
mod pack_tests;
