//! What the oldest `typography.<配置>` lines meant, read once so they stop outranking the window.
//!
//! Size, family and wrapping are one choice for the window today. They used to be a
//! configuration's parameters, and the 排版… sheet wrote the same value into every configuration
//! at once; a line written that way outranked `[window]` at the next launch, which is how a
//! global property came back as a per-file one. The migration below folds those copies into
//! `[window]` and drops them, while a value the reader wrote by hand — one that differs from the
//! window's — is kept and keeps working as the override it was meant to be.

use super::settings::Settings;

impl Settings {
    /// Fold what an older build copied into every configuration's line back into `[window]`.
    ///
    /// `size_set` and `font_set` say whether `[window]` spoke for itself; when it did not, the
    /// first line's value is the only record of the reader's choice, so it becomes the window's.
    ///
    /// A field whose value matches the window's is the copy, and it goes: a line that kept it
    /// would outrank the window again. A field that differs is the reader's own override and
    /// stays. The oldest form had no keys at all (`0,15,1` meant font, size, then wrapping), so
    /// it is read positionally and dropped whole — its wrapping half is the window's now.
    pub(crate) fn migrate_typography(&mut self, size_set: bool, font_set: bool) {
        let mut lines = Vec::new();
        let (mut adopted_size, mut adopted_font) = (size_set, font_set);
        for (name, line) in std::mem::take(&mut self.typography) {
            if !line.contains('=') {
                let numbers: Vec<f32> =
                    line.split(',').filter_map(|field| field.trim().parse().ok()).collect();
                if numbers.len() >= 2 {
                    if !adopted_font {
                        self.font = numbers[0].round().clamp(0.0, 3.0) as u8;
                        adopted_font = true;
                    }
                    if !adopted_size {
                        self.font_size = numbers[1];
                        adopted_size = true;
                    }
                }
                continue;
            }
            let mut kept = Vec::new();
            for field in line.split(',').map(str::trim).filter(|field| !field.is_empty()) {
                let (key, value) = field.split_once('=').unwrap_or(("", field));
                match (key, value.parse::<f32>()) {
                    ("size", Ok(size)) => {
                        if !adopted_size {
                            self.font_size = size;
                            adopted_size = true;
                        } else if (size - self.font_size).abs() >= 0.01 {
                            kept.push(field.to_owned());
                        }
                    }
                    ("font", Ok(code)) => {
                        let code = code.round().clamp(0.0, 3.0) as u8;
                        if !adopted_font {
                            self.font = code;
                            adopted_font = true;
                        } else if code != self.font {
                            kept.push(field.to_owned());
                        }
                    }
                    ("wrap", _) => {}
                    _ => kept.push(field.to_owned()),
                }
            }
            if !kept.is_empty() {
                lines.push((name, kept.join(",")));
            }
        }
        self.typography = lines.into_iter().collect();
    }
}
