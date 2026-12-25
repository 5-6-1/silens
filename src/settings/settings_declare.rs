#[path = "settings/model/tools.rs"]
mod tools;
pub(crate) use self::tools::{default_tools, tool_names};
#[path = "settings/forms/draft.rs"]
pub(crate) mod draft;
#[path = "settings/forms/fields.rs"]
pub(crate) mod fields;
#[path = "settings/forms/notes.rs"]
pub(crate) mod notes;
#[path = "settings/model/typed.rs"]
pub(crate) mod typed;
#[path = "settings/forms/view.rs"]
pub(crate) mod view;
#[path = "settings/model/words.rs"]
pub(crate) mod words;
pub(crate) use self::typed::{Problem, diagnose};

/// Where the file lives, and the two calls that touch it.
#[path = "settings/model/file.rs"]
mod file;
pub use self::file::path;
#[cfg(test)]
pub(crate) use self::file::with_test_path;
