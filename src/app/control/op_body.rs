//! The bodies of the ops that need more than one line: selection, edits, configuration, folding.
//!
//! They live here so [`super::op_run::App::run`] stays a readable index of intents, and so the
//! command channel, the menu and the MCP adapter cannot grow a second copy of any of them.

use super::op::Reply;
use crate::*;

impl App {
    /// `tab <index>`: make one tab the active one, the way clicking it does.
    pub(super) fn op_tab(&mut self, index: usize) -> Reply {
        if index >= self.tabs.len() {
            return Reply::error(format!("没有第 {index} 个标签（共 {} 个）", self.tabs.len()));
        }
        self.activate(index);
        Reply::ok(format!("tab {index}"))
    }

    pub(super) fn op_select(&mut self, start: usize, end: usize) -> Reply {
        let active = self.active;
        let Some(doc) = self.state.get_mut(active).and_then(|state| state.edit.editor.as_mut())
        else {
            return Reply::error("这一侧没有源码缓冲——先切到语法");
        };
        // A byte offset from outside the program can land inside a character, and the editor has
        // no caret to put there: snap to the nearest boundary before it moves.
        let snap = |at: usize| crate::app::edit::doc_mapped::snap(doc, at);
        let end = snap(end);
        let start = snap(start).min(end);
        doc.move_caret(start, false);
        doc.move_caret(end, true);
        Reply::ok(format!("selected {start}..{end}"))
    }

    pub(super) fn op_insert(&mut self, row: usize, column: usize, text: &str) -> Reply {
        let active = self.active;
        let Some(doc) = self.state.get_mut(active).and_then(|state| state.edit.editor.as_mut())
        else {
            return Reply::error("这一侧没有源码缓冲——先切到语法");
        };
        // A 1-based row, as `find` and `goto` report it.
        let offset = doc.index_of(row.saturating_sub(1), column);
        if doc.mapped_arc().is_some() {
            return Reply::error("这个文件是只读的（大文件），不能用 insert");
        }
        doc.replace_range(offset, offset, text);
        let caret = doc.caret();
        if let Some(state) = self.state.get_mut(active) {
            state.edit.dirty = true;
            state.view.edit_pending = true;
        }
        // Anything derived from the text is stale; the frame will notice the length change, but
        // the line index and the search must be told now.
        self.render = None;
        Reply::ok(format!("inserted at {offset}, caret {caret}"))
    }

    pub(super) fn op_replace(&mut self, query: &str, text: &str) -> Reply {
        let active = self.active;
        let Some(doc) = self.state.get_mut(active).and_then(|state| state.edit.editor.as_mut())
        else {
            return Reply::error("这一侧没有源码缓冲——先切到语法");
        };
        if doc.mapped_arc().is_some() {
            return Reply::error("这个文件是只读的（大文件），不能用 replace");
        }
        let hits = doc.find(query, false);
        if hits.is_empty() {
            return Reply::ok("replaced 0");
        }
        let count = hits.len();
        // One edit for the whole sweep: a `replace_range` per hit costs time in proportion to the
        // document, so thousands of hits took minutes.
        let whole = doc.text().to_string();
        let rebuilt = crate::app::find::find::spliced(&whole, &hits, text);
        let len = doc.len();
        doc.session(true);
        doc.replace_range(0, len, &rebuilt);
        doc.session(false);
        if let Some(state) = self.state.get_mut(active) {
            state.edit.dirty = true;
            state.view.edit_pending = true;
        }
        self.render = None;
        Reply::ok(format!("replaced {count}"))
    }

    pub(super) fn op_config(&mut self, name: &str) -> Reply {
        // No name asks which configuration is in force, the way a bare `syntax` asks which
        // grammar is: it used to answer "没有这个配置：" for an empty name, a riddle (#C11).
        if name.is_empty() {
            return Reply::ok(crate::CONFIGURES[self.resolved_config()].name());
        }
        let Some(index) = configure::by_name(name) else {
            return Reply::error(format!("没有这个配置：{name}"));
        };
        let index = self.chose_config(index);
        // Same memory the picker keeps: a choice made here is a choice made by the reader.
        if let Some(suffix) = self.active_suffix() {
            self.settings.config_for.insert(suffix, CONFIGURES[index].name().to_owned());
            self.settings.save();
        }
        Reply::ok(CONFIGURES[index].name())
    }

    pub(super) fn op_syntax(&mut self, language: &str) -> Reply {
        let Some(suffix) = self.active_suffix() else {
            return Reply::error("这个标签没有扩展名，无法指定语法");
        };
        // No argument asks a question; it used to answer one by silently deleting the setting,
        // which is the same shape of accident as `close` throwing a tab away. Clearing is now
        // spelled out, and a query writes nothing.
        if language.is_empty() {
            let current =
                self.settings.syntax.get(&suffix).cloned().unwrap_or_else(|| "自动".to_owned());
            return Reply::ok(format!("{suffix} -> {current}"));
        }
        if language == "clear" {
            self.settings.syntax.remove(&suffix);
            self.settings.save();
            self.refresh_highlight();
            return Reply::ok(format!("{suffix} -> 自动"));
        }
        self.settings.syntax.insert(suffix.clone(), language.to_owned());
        self.settings.save();
        self.refresh_highlight();
        Reply::ok(format!("{suffix} -> {language}"))
    }

    /// Turn the source companion on or off for the configuration this page is drawn by.
    ///
    /// The switch belongs to the page, not the window: a document and a grid keep separate
    /// answers, and the one being drawn is the one answering. Whether there is anything to put
    /// in the column is still the page's own business — "on" with a blank column would read as a
    /// failure of the switch.
    pub(super) fn op_compare(&mut self, open: bool) -> Reply {
        self.set_parameter("compare", if open { 1.0 } else { 0.0 });
        self.persist();
        let companion = CONFIGURES[self.resolved_config()].companion();
        let state = if open { "on" } else { "off" };
        Reply::ok(format!("compare {state}{}", companion.said()))
    }

    pub(super) fn op_typography(&mut self, change: Option<(String, f32)>) -> Reply {
        let index = self.resolved_config();
        if let Some((key, value)) = change {
            // The configuration's parameter is the truth; nothing else is written. The keys are
            // `'static` because the parameters are declared at compile time.
            let key = match key.as_str() {
                "size" => "size",
                "wrap" => "wrap",
                other => return Reply::error(format!("没有这个参数：{other}")),
            };
            self.set_parameter(key, value);
            self.typography_changed = true;
            self.persist();
            self.render = None;
        }
        // Report what this tab actually draws with: a suffix rule outranks the table it sits on.
        let get = |key: &str| self.active_value(key).unwrap_or(f32::NAN);
        Reply::ok(format!("{} size {} wrap {}", CONFIGURES[index].name(), get("size"), get("wrap")))
    }

    /// Change one value of the settings file, then make it true of the window right now.
    pub(crate) fn op_setting(&mut self, key: &str, value: &str) -> Reply {
        // A font that is not on this disk would be accepted and then silently not used, so refuse
        // it before anything is written (#B47's other half).
        if key == "font_file" && !value.trim().is_empty() && !std::path::Path::new(value).exists() {
            return Reply::error(format!("没有这个字体文件：{value}"));
        }
        if let Err(why) = self.settings.set(key, value) {
            return match why {
                crate::settings::Unset::Unknown => Reply::error(format!("没有这个设置：{key}")),
                crate::settings::Unset::Value => {
                    Reply::error(format!("这个值不能用：{} = {}{}", key, value, hint_for(key)))
                }
                crate::settings::Unset::Dotted => Reply::error(format!(
                    "扩展名里不能再有句点：{key}（这里说「扩展名」指文件名的最后一段，x.tar.gz 是 gz）{}",
                    dotted_advice(key)
                )),
            };
        }
        // The font may have changed size or family, and a text configuration has to re-lay out.
        self.fonts_dirty = true;
        self.render = None;
        if repaints_the_look(key) {
            self.theme_pending = true;
        }
        self.persist();
        // `font_size` is the fallback, not the answer, once a configuration carries its own size:
        // saying "font_size = 60" while the page still draws at 13 would be exactly the kind of
        // quiet lie this channel is supposed to have stopped telling (#B47).
        let shadowed = (key == "font_size").then(|| self.active_value("size")).flatten();
        Reply::ok(match shadowed {
            Some(size) => format!(
                "font_size = {value}（这个配置自己的字号是 {size}，界面仍按它画；改字号请用 typography <配置> size <数>）"
            ),
            None => format!("{key} = {value}"),
        })
    }

    pub(super) fn op_save(&mut self) -> Reply {
        // The save path can refuse once (an external change it has not been told about yet);
        // report its message rather than a canned success — that lie is how it went unseen.
        self.notice = None;
        self.save();
        let line = super::notice::answer_for(self.notice.as_ref());
        match line.strip_prefix("error: ") {
            Some(text) => Reply::error(text.trim_end()),
            None => {
                let text = line.strip_prefix("ok ").unwrap_or("").trim_end();
                Reply::ok(if text.is_empty() { "saved" } else { text })
            }
        }
    }

    pub(super) fn op_fold(&mut self, line: Option<usize>) -> Reply {
        let Some(state) = self.state.get_mut(self.active) else {
            return Reply::error("没有打开的标签");
        };
        let Some(doc) = state.edit.editor.as_mut() else {
            return Reply::error("没有打开的标签");
        };
        // Line numbers start at 1; `0` used to underflow and be reported as a command that does
        // not exist.
        if line == Some(0) {
            return Reply::error("行号从 1 开始");
        }
        let row = match line {
            Some(line) => line - 1,
            None => doc.line_col(doc.caret()).0,
        };
        if row >= doc.line_count() {
            return Reply::error(format!("没有第 {} 行", row + 1));
        }
        state.view.folds.toggle(doc, row);
        self.render = None;
        Reply::ok(format!(
            "folds {} rows hidden {}",
            state.view.folds.len(),
            state.view.folds.hidden_total()
        ))
    }

    pub(super) fn op_unfold(&mut self) -> Reply {
        let Some(state) = self.state.get_mut(self.active) else {
            return Reply::error("没有打开的标签");
        };
        let closed = state.view.folds.len();
        state.view.folds.clear();
        self.render = None;
        Reply::ok(format!("unfolded {closed}"))
    }

    pub(super) fn op_undo(&mut self, undo: bool) -> Reply {
        // One implementation with the Ctrl+Z path, or the two drift and only one of them
        // re-derives the modified mark.
        self.undo_in_model(undo);
        let caret = self
            .state
            .get(self.active)
            .and_then(|state| state.edit.editor.as_ref())
            .map_or(0, |doc| doc.caret());
        let dirty = self.state.get(self.active).is_some_and(|state| state.edit.dirty);
        Reply::ok(format!(
            "{} caret {caret} {}",
            if undo { "undo" } else { "redo" },
            if dirty { "dirty" } else { "clean" }
        ))
    }
}

/// Whether changing this setting repaints the whole look rather than just the text.
///
/// The mode, the pack name and the brightness each move every colour in the window, so the next
/// frame has to install the palette again. Missing one of them is invisible in a test that only
/// reads the settings back: the file says `Material Palenight` while the page stays as it was.
fn repaints_the_look(key: &str) -> bool {
    matches!(key, "theme" | "theme_name" | "brightness")
}

/// What a value this build can hold looks like, for the keys where a range is the whole story.
fn hint_for(key: &str) -> &'static str {
    match key {
        "brightness" => "（-20 到 20）",
        "font_size" => "（6 到 96）",
        "tab_width" => "（1 到 16）",
        "renderer" => "（auto / glow / wgpu / software）",
        _ => "",
    }
}

/// The same key with only its last suffix segment kept, so the refusal comes with a way out.
fn dotted_advice(key: &str) -> String {
    // `rule.<suffix>.<field>` keeps its field, `config_for.<suffix>` / `syntax.<suffix>` do not.
    let (scope, suffix, field) = if let Some(rest) = key.strip_prefix("rule.") {
        match rest.rsplit_once('.') {
            Some((suffix, field)) => ("rule", suffix, Some(field)),
            None => return String::new(),
        }
    } else {
        match key.split_once('.') {
            Some((table, suffix)) if table != "typography" => (table, suffix, None),
            _ => return String::new(),
        }
    };
    let last = suffix.rsplit('.').next().unwrap_or(suffix);
    match field {
        Some(field) => format!("；想给这种文件用就写 {scope}.{last}.{field}"),
        None => format!("；想给这种文件用就写 {scope}.{last}"),
    }
}

#[cfg(test)]
mod look_tests {
    use super::repaints_the_look;

    #[test]
    fn every_setting_that_moves_the_colours_repaints_the_look() {
        for key in ["theme", "theme_name", "brightness"] {
            assert!(repaints_the_look(key), "{key} changes the look and must install it");
        }
        for key in ["size", "wrap", "tab_width"] {
            assert!(!repaints_the_look(key), "{key} does not move a colour");
        }
    }
}
