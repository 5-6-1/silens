//! The shared artifact cache: textures and text a renderer produced once.

use std::collections::HashMap;

use egui::TextureHandle;

#[derive(Clone)]
pub struct Artifact {
    pub texture: Option<TextureHandle>,
    /// Text a renderer produced once (PDF text layer, parsed Markdown, ...).
    pub text: Option<String>,
    pub bytes: usize,
}

/// A shared, byte-budgeted cache: renderers key it (path + mtime + size) so expensive work
/// (resvg, layout) is not repeated per frame.
pub struct Cache {
    entries: HashMap<String, Artifact>,
    bytes: usize,
    budget: usize,
}

impl Default for Cache {
    fn default() -> Self {
        Self::new(64 * 1024 * 1024)
    }
}

impl Cache {
    pub fn new(budget: usize) -> Self {
        Self { entries: HashMap::new(), bytes: 0, budget }
    }

    pub fn entry(&self, key: &str) -> Option<&Artifact> {
        self.entries.get(key)
    }

    pub fn put(&mut self, key: String, artifact: Artifact) {
        self.entries.insert(key, artifact);
        self.bytes = self.entries.values().map(|entry| entry.bytes).sum();
        while self.bytes > self.budget && self.entries.len() > 1 {
            let Some(victim) = self.entries.keys().next().cloned() else {
                break;
            };
            if let Some(removed) = self.entries.remove(&victim) {
                self.bytes = self.bytes.saturating_sub(removed.bytes);
            }
        }
    }
}
