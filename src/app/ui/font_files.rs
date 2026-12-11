//! Where the system keeps its faces, and how a saved name becomes a path.
//!
//! The system folder was the literal `C:/Windows/Fonts` and every face a literal path under it.
//! That is only true when Windows sits on C:, and it never matched a face whose file name has a
//! different case than the settings file. Both questions are answered here, in one place.

/// Full path of an installed face, looking in both folders.
///
/// The caller only has the file name, and a per-user face is not in the system folder, so
/// the search has to happen here rather than at the call sites.
pub(crate) fn font_path(name: &str) -> String {
    if let Some(found) = face_file(name) {
        return found.to_string_lossy().into_owned();
    }
    format!("{}/{name}", system_font_dir().display())
}

/// Where Windows keeps its own faces.
///
/// The folder was a literal `C:/Windows/Fonts`, which is only true when Windows is installed on
/// C:. `%WINDIR%` is what Windows itself uses, and it is right on every drive.
pub(crate) fn system_font_dir() -> std::path::PathBuf {
    system_font_dir_of(std::env::var_os("WINDIR").or_else(|| std::env::var_os("SystemRoot")))
}

fn system_font_dir_of(windir: Option<std::ffi::OsString>) -> std::path::PathBuf {
    windir
        .map(|dir| std::path::PathBuf::from(dir).join("Fonts"))
        .unwrap_or_else(|| std::path::PathBuf::from("C:/Windows/Fonts"))
}

/// The installed file for a face name, whatever its case.
///
/// The settings file stores a lower-case name, while the folder holds `Consola.ttf` and
/// friends: comparing names case-insensitively is the only way a saved choice keeps working.
fn face_file(name: &str) -> Option<std::path::PathBuf> {
    face_file_in(&font_folders(), name)
}

fn face_file_in(folders: &[String], name: &str) -> Option<std::path::PathBuf> {
    folders
        .iter()
        .filter_map(|folder| std::fs::read_dir(folder).ok())
        .flatten()
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .find(|path| {
            path.file_name().is_some_and(|file| file.to_string_lossy().eq_ignore_ascii_case(name))
        })
}

/// The bytes of an installed face, if this system has it.
pub(super) fn read_face(name: &str) -> Option<Vec<u8>> {
    face_file(name).and_then(|path| std::fs::read(path).ok())
}

/// Faces installed on this system, as file names, sorted and capped.
///
/// Only the file name is kept: the folder is a constant, and a name is what the settings
/// file stores. `.ttc` collections are accepted because Windows ships its CJK faces that
/// way and egui's loader takes the first face of the collection.
pub(crate) fn system_faces() -> Vec<String> {
    // Two folders: Windows ships faces in the system one, and every face installed for a
    // single user lands in the other. Reading only the first is why the list was short.
    let mut faces: Vec<String> = Vec::new();
    for folder in font_folders() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        faces.extend(entries.filter_map(|entry| entry.ok()).filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            is_font_file(&name).then_some(name)
        }));
    }
    faces.sort();
    faces.dedup();
    faces.truncate(600);
    faces
}

/// Where Windows keeps fonts. The per-user folder exists since Windows 10 1809.
fn font_folders() -> Vec<String> {
    let mut folders = vec![system_font_dir().to_string_lossy().into_owned()];
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        folders.push(format!("{}/Microsoft/Windows/Fonts", local.to_string_lossy()));
    }
    folders
}

/// Every extension a single-face font or a collection uses.
fn is_font_file(name: &str) -> bool {
    [".ttf", ".ttc", ".otf", ".otc"].iter().any(|extension| name.ends_with(extension))
}

/// The face saved in the settings, read once when the window is created.
pub(crate) fn chosen_face() -> Option<String> {
    crate::settings::Settings::load().font_file
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_offers_usable_faces() {
        let faces = system_faces();
        if !system_font_dir().exists() {
            return;
        }
        assert!(!faces.is_empty(), "a Windows font folder holds faces");
        for face in &faces {
            assert!(is_font_file(face), "{face}");
        }
        assert!(faces.len() <= 400, "the list is capped");
    }

    #[test]
    fn a_face_name_becomes_a_path() {
        // The system folder holds this one, and the path comes back with the file's own case.
        let path = font_path("consola.ttf");
        let name = std::path::Path::new(&path)
            .file_name()
            .map(|name| name.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        assert_eq!(name, "consola.ttf", "{path}");
        assert!(std::path::Path::new(&path).exists(), "{path}");
    }

    #[test]
    fn the_font_folder_follows_the_windows_directory() {
        // Windows on another drive: the literal constant was wrong there.
        assert_eq!(
            system_font_dir_of(Some("D:\\Win".into())),
            std::path::PathBuf::from("D:\\Win").join("Fonts")
        );
        // Nothing in the environment: the old constant stays as the last resort.
        assert_eq!(system_font_dir_of(None), std::path::PathBuf::from("C:/Windows/Fonts"));
    }

    #[test]
    fn a_saved_face_name_matches_whatever_its_case() {
        let folder = std::env::temp_dir().join(format!("jo-faces-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("Consola.TTF"), b"x").unwrap();
        let folders = vec![folder.to_string_lossy().into_owned()];
        let found = face_file_in(&folders, "consola.ttf").expect("case does not matter");
        assert_eq!(found.file_name().unwrap(), "Consola.TTF");
        assert!(face_file_in(&folders, "missing.ttf").is_none());
        std::fs::remove_dir_all(&folder).ok();
    }
    #[test]
    fn every_font_extension_counts() {
        for name in ["arial.ttf", "msyh.ttc", "font.otf", "font.otc"] {
            assert!(is_font_file(name), "{name}");
        }
        for name in ["readme.txt", "arial.fon", "font"] {
            assert!(!is_font_file(name), "{name}");
        }
    }

    #[test]
    fn the_user_font_folder_is_searched_too() {
        let folders = font_folders();
        assert!(folders.iter().any(|folder| folder.ends_with("Fonts")), "{folders:?}");
        assert_eq!(folders[0], system_font_dir().to_string_lossy());
        if std::env::var_os("LOCALAPPDATA").is_some() {
            assert!(
                folders.iter().any(|folder| folder.contains("Microsoft/Windows/Fonts")),
                "per-user faces are installed outside the system folder: {folders:?}"
            );
        }
    }
}
