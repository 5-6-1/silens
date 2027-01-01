//! User choices for the optional language service.
//!
//! Current files keep these switches in the language-service section of `settings.conf`; a
//! legacy `lsp.conf` is still read and is backed up on the first save. Off by default. Turning
//! it on never authorises a project: every project/server pair must be approved explicitly, and
//! changing the command invalidates that approval.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub(crate) const BUILTIN: &[(&str, &str)] = &[
    ("rust", "rust-analyzer"),
    ("python", "pyright-langserver --stdio"),
    ("typescript", "typescript-language-server --stdio"),
    ("javascript", "typescript-language-server --stdio"),
    ("go", "gopls"),
    ("c", "clangd"),
    ("cpp", "clangd"),
    ("lua", "lua-language-server"),
    ("toml", "taplo lsp stdio"),
    ("json", "vscode-json-language-server --stdio"),
    ("yaml", "yaml-language-server --stdio"),
];

#[derive(Clone, Debug)]
pub(crate) struct Config {
    pub(crate) enabled: bool,
    /// Draw type and parameter hints sent by the server. On by default once a server runs.
    pub(crate) inlay_hints: bool,
    /// Ask the server to format right after a trigger character. Off unless requested.
    pub(crate) on_type_formatting: bool,
    /// Tint parameters, fields, methods and types from Rust semantic tokens. On by default.
    pub(crate) semantic_colors: bool,
    pub(crate) servers: BTreeMap<String, String>,
    /// `root<TAB>language<TAB>command`: changing the command asks again.
    pub(crate) approved: BTreeSet<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: false,
            inlay_hints: true,
            on_type_formatting: false,
            semantic_colors: true,
            servers: BTreeMap::new(),
            approved: BTreeSet::new(),
        }
    }
}

impl Config {
    pub(crate) fn path() -> Option<PathBuf> {
        Some(crate::paths::under(&crate::paths::profile()?).join("lsp.conf"))
    }

    pub(crate) fn load() -> Self {
        let legacy = Self::path().and_then(|path| std::fs::read_to_string(path).ok());
        if let Some(text) = legacy.filter(|text| !text.trim().is_empty()) {
            return Self::parse(&text);
        }
        let settings = crate::settings::Settings::load();
        Self {
            enabled: settings.lsp_enabled,
            inlay_hints: settings.lsp_inlay_hints,
            on_type_formatting: settings.lsp_on_type_formatting,
            semantic_colors: settings.lsp_semantic_colors,
            servers: settings.lsp_servers,
            approved: settings.lsp_approved.into_iter().collect(),
        }
    }

    pub(crate) fn parse(text: &str) -> Self {
        let mut config = Self::default();
        for line in text.lines() {
            let line = line.trim();
            let Some((key, value)) = line.split_once('=') else { continue };
            let key = key.trim();
            let value = value.trim();
            match key {
                "enabled" => config.enabled = value == "true",
                "inlay_hints" => config.inlay_hints = value != "false",
                "on_type_formatting" => config.on_type_formatting = value == "true",
                "semantic_colors" => config.semantic_colors = value != "false",
                "approved" => {
                    if !value.is_empty() {
                        config.approved.insert(value.to_owned());
                    }
                }
                _ => {
                    if let Some(language) = key.strip_prefix("server.") {
                        config.servers.insert(language.to_owned(), value.to_owned());
                    }
                }
            }
        }
        config
    }

    #[cfg(test)]
    pub(crate) fn render(&self) -> String {
        let mut out = format!(
            "# silens language services; off unless enabled here\nenabled = {}\ninlay_hints = {}\non_type_formatting = {}\nsemantic_colors = {}\n",
            self.enabled, self.inlay_hints, self.on_type_formatting, self.semantic_colors
        );
        for (language, command) in &self.servers {
            out.push_str(&format!("server.{language} = {command}\n"));
        }
        for approved in &self.approved {
            out.push_str(&format!("approved = {approved}\n"));
        }
        out
    }

    pub(crate) fn save(&self) {
        let mut settings = crate::settings::Settings::load();
        settings.lsp_enabled = self.enabled;
        settings.lsp_inlay_hints = self.inlay_hints;
        settings.lsp_on_type_formatting = self.on_type_formatting;
        settings.lsp_semantic_colors = self.semantic_colors;
        settings.lsp_servers = self.servers.clone();
        settings.lsp_approved = self.approved.iter().cloned().collect();
        settings.save();
        if let Some(path) = Self::path()
            && path.is_file()
        {
            let backup = path.with_extension("conf.bak");
            let _ = std::fs::rename(path, backup);
        }
    }

    pub(crate) fn command(&self, language: &str) -> Option<String> {
        if let Some(command) = self.servers.get(language) {
            return (!command.trim().is_empty()).then(|| command.trim().to_owned());
        }
        BUILTIN.iter().find(|(name, _)| *name == language).map(|(_, command)| (*command).to_owned())
    }

    /// The reader picked "custom command" for `language`: remember the choice at once and return
    /// the draft to edit. The sheet derives its custom mode from `servers`, so a choice kept only
    /// in the widget state vanished on the next repaint; a language without a stored or builtin
    /// command starts from the detected one.
    pub(crate) fn choose_custom_command(&mut self, language: &str, detected: &str) -> String {
        let command = self
            .command(language)
            .filter(|command| !command.trim().is_empty())
            .unwrap_or_else(|| detected.to_owned());
        self.servers.insert(language.to_owned(), command.clone());
        command
    }

    pub(crate) fn is_approved(&self, root: &Path, language: &str, command: &str) -> bool {
        self.approved.contains(&approval_key(root, language, command))
    }

    pub(crate) fn approve(&mut self, root: &Path, language: &str, command: &str) {
        self.approved.insert(approval_key(root, language, command));
    }
}

fn approval_key(root: &Path, language: &str, command: &str) -> String {
    format!("{}\t{language}\t{command}", root.to_string_lossy())
}

/// Which server family serves a path, or none. Unknown types stay plain text.
pub(crate) fn language_of(path: &Path) -> Option<&'static str> {
    let name = path.file_name()?.to_string_lossy().to_ascii_lowercase();
    let extension = path.extension()?.to_string_lossy().to_ascii_lowercase();
    let language = match extension.as_str() {
        "rs" => "rust",
        "py" | "pyi" => "python",
        "ts" | "tsx" | "mts" | "cts" => "typescript",
        "js" | "jsx" | "mjs" | "cjs" => "javascript",
        "go" => "go",
        "c" | "h" => "c",
        "cc" | "cpp" | "cxx" | "hpp" | "hh" => "cpp",
        "lua" => "lua",
        "toml" => "toml",
        "json" | "jsonc" => "json",
        "yaml" | "yml" => "yaml",
        _ => return None,
    };
    Some(if name == "Cargo.toml" { "toml" } else { language })
}

/// The project root: nearest ancestor holding a project marker, else the file's folder.
pub(crate) fn project_root(path: &Path) -> PathBuf {
    let start = path.parent().unwrap_or(Path::new("."));
    let markers = [
        "Cargo.toml",
        "go.mod",
        "package.json",
        "pyproject.toml",
        "setup.py",
        "tsconfig.json",
        "compile_commands.json",
        ".git",
        "build.zig",
        "CMakeLists.txt",
    ];
    for ancestor in start.ancestors() {
        if markers.iter().any(|marker| ancestor.join(marker).exists()) {
            return friendly_canonical(ancestor);
        }
    }
    friendly_canonical(start)
}

/// Canonical path without the `\\?\` verbatim prefix, which reads badly in consent keys.
pub(in crate::lsp) fn friendly_canonical(path: &Path) -> PathBuf {
    let canonical = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let text = canonical.to_string_lossy().into_owned();
    match text.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with(r"UNC\") => PathBuf::from(rest),
        _ => canonical,
    }
}

/// Split a command like `clangd --background-index` without invoking a shell.
pub(crate) fn split_command(command: &str) -> Result<(String, Vec<String>), String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut quote = None;
    for ch in command.trim().chars() {
        match (quote, ch) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => current.push(c),
            (None, '"' | '\'') => quote = Some(ch),
            (None, c) if c.is_whitespace() => {
                if !current.is_empty() {
                    parts.push(std::mem::take(&mut current));
                }
            }
            (None, c) => current.push(c),
        }
    }
    if quote.is_some() {
        return Err("unterminated quote in language server command".to_owned());
    }
    if !current.is_empty() {
        parts.push(current);
    }
    let mut iter = parts.into_iter();
    let program = iter.next().ok_or_else(|| "empty language server command".to_owned())?;
    Ok((program, iter.collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_and_approval_round_trip() {
        let mut config = Config::parse(
            "enabled = true\ninlay_hints = false\non_type_formatting = true\nsemantic_colors = false\nserver.rust = rust-analyzer --stdio\napproved = r\tx\ty\n",
        );
        assert!(config.enabled);
        assert!(!config.inlay_hints);
        assert!(config.on_type_formatting);
        assert_eq!(config.command("rust").as_deref(), Some("rust-analyzer --stdio"));
        config.approve(Path::new("r"), "rust", "cmd");
        let again = Config::parse(&config.render());
        assert!(again.is_approved(Path::new("r"), "rust", "cmd"));
        assert!(!again.is_approved(Path::new("r"), "rust", "other"));
        assert!(!again.inlay_hints);
        assert!(again.on_type_formatting);
        assert!(!again.semantic_colors);
        let defaults = Config::parse("enabled = true\n");
        assert!(defaults.inlay_hints);
        assert!(!defaults.on_type_formatting);
        assert!(defaults.semantic_colors);
    }

    #[test]
    fn commands_are_not_interpreted_by_a_shell() {
        assert_eq!(
            split_command("cargo run").unwrap(),
            ("cargo".to_owned(), vec!["run".to_owned()])
        );
        assert!(split_command("\"unterminated").is_err());
        assert!(split_command("  ").is_err());
    }

    #[test]
    fn languages_follow_extensions_and_unknown_stay_plain() {
        assert_eq!(language_of(Path::new("a/b.rs")), Some("rust"));
        assert_eq!(language_of(Path::new("notes.xyz")), None);
        assert_eq!(language_of(Path::new("Makefile")), None);
    }
}
