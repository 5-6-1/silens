//! Configuration instances: one per open file, owned by its tab.
//!
//! The shell used to hold a single renderer next to the tab list and drop it on every switch.
//! An instance now lives in the tab it belongs to: switching tabs keeps each tab's instance,
//! switching a tab's configuration or closing the tab releases it for good.

use super::*;
#[cfg(test)]
use crate::configure::markdown::MarkdownRender;

impl App {
    /// The active tab's configuration instance, when it has been created.
    pub(crate) fn instance(&self) -> Option<&dyn crate::configure::Render> {
        let instance = self.state.get(self.active)?.instance.as_ref()?;
        Some(&*instance.render)
    }

    /// The active tab's configuration instance for the shell's own calls into it.
    pub(crate) fn instance_mut(&mut self) -> Option<&mut Box<dyn crate::configure::Render>> {
        let instance = self.state.get_mut(self.active)?.instance.as_mut()?;
        Some(&mut instance.render)
    }

    /// The active tab's Markdown session, when that is the configuration it is drawn with.
    #[cfg(test)]
    pub(crate) fn markdown(&self) -> Option<&MarkdownRender> {
        self.instance()?.markdown_session()
    }

    /// The active tab's Markdown session, for the tools and dialogs that leave it a message.
    #[cfg(test)]
    pub(crate) fn markdown_mut(&mut self) -> Option<&mut MarkdownRender> {
        self.instance_mut()?.markdown_session_mut()
    }

    /// Make sure the active tab has an instance for the configuration it resolves to now.
    pub(crate) fn ensure_instance(&mut self) {
        self.ensure_instance_for(self.active);
    }

    /// Create one tab's instance on first use, or replace it when the tab's configuration changed.
    pub(crate) fn ensure_instance_for(&mut self, index: usize) {
        let config = self.resolved_config_for(index);
        if self
            .state
            .get(index)
            .and_then(|state| state.instance.as_ref())
            .is_some_and(|instance| instance.config == config)
        {
            return;
        }
        // The old instance is dropped before the new one is asked for: a configuration switch
        // must not let the previous instance live on beside its replacement.
        self.cancel_tab_work(index);
        if let Some(state) = self.state.get_mut(index) {
            state.instance = None;
        }
        let Some((render, session)) =
            self.tabs.get(index).and_then(|doc| configure(config).render_with_session(doc))
        else {
            return;
        };
        let mut values = self.config_values.get(config).cloned().unwrap_or_default();
        if let Some(mapping) = self.mappings.get(self.suffix_of(index).as_deref()) {
            for (key, value) in &mapping.values {
                values.insert(key, value.clone());
            }
        }
        // A tab keeps its own table per configuration while its instance is released. Restore
        // that table first, then let the current template fill keys this tab has never seen.
        if let Some(state) = self.state.get_mut(index) {
            if let Some(saved) = state.file.parameters.get(&config) {
                for (key, value) in saved {
                    if configure(config).parameters().iter().any(|parameter| parameter.key == *key)
                        && values.contains_key(key)
                    {
                        values.insert(key, value.clone());
                    }
                }
            }
            state.file.parameters.insert(config, values.clone());
        }
        let lsp_lease = self.file_path_of(index);
        if let Some(state) = self.state.get_mut(index) {
            state.instance =
                Some(TabInstance { config, render, session, lsp_lease: lsp_lease.clone(), values });
        }
        if let Some(path) = lsp_lease {
            self.lsp.lease_document(path);
        }
    }

    /// Point this frame's plain helpers at the active instance's session handle.
    ///
    /// A renderer that hosts no plain body gets a fresh empty handle installed, so state left
    /// over from a previous tab can never be read through the context during this frame.
    pub(crate) fn open_plain_session(&mut self, ctx: &egui::Context) {
        self.ensure_instance();
        let handle = self
            .state
            .get(self.active)
            .and_then(|state| state.instance.as_ref())
            .map(|instance| instance.session.clone())
            .unwrap_or_else(crate::configure::plain::session::empty);
        crate::configure::plain::session::install(ctx, handle);
    }

    /// Point helpers after the frame at the instance that is active now.
    ///
    /// A frame that switched tab or configuration drops the old instance and installs the new
    /// instance's handle, so later readers (status helpers, tests) never see the replaced tab.
    pub(crate) fn close_plain_session(&mut self, ctx: &egui::Context) {
        let handle = self
            .state
            .get(self.active)
            .and_then(|state| state.instance.as_ref())
            .map(|instance| instance.session.clone())
            .unwrap_or_else(crate::configure::plain::session::empty);
        crate::configure::plain::session::install(ctx, handle);
    }

    /// Release one tab's instance: the configuration switch, reload, or rename path.
    pub(crate) fn release_instance(&mut self, index: usize) {
        self.cancel_tab_work(index);
        let lease = self
            .state
            .get(index)
            .and_then(|state| state.instance.as_ref())
            .and_then(|instance| instance.lsp_lease.clone());
        if let Some(state) = self.state.get_mut(index) {
            state.instance = None;
        }
        if let Some(path) = lease {
            self.lsp.return_lease(&path);
        }
    }

    /// Release every tab's instance, for changes that can move tabs to new configurations.
    pub(crate) fn release_instances(&mut self) {
        for index in 0..self.state.len() {
            self.release_instance(index);
        }
    }

    /// Stop the background work a tab's configuration session started. Dropping a job cancels
    /// its progress flag, and the worker checks that flag between chunks.
    fn cancel_tab_work(&mut self, index: usize) {
        // Loads of a file and the hash that settles its dirty mark belong to the file, not to a
        // configuration session: a switch must not leave the tab without either answer.
        self.loads.retain(|load| load.tab != index);
        if let Some(state) = self.state.get_mut(index) {
            state.view.outline_job = None;
            state.view.wrap_tail = None;
        }
    }

    /// Tell the active instance that the content or its parameters changed, so its derived
    /// caches refresh in place instead of the instance being destroyed and re-created.
    pub(crate) fn refresh_instance(&mut self) {
        if let Some(render) = self.instance_mut() {
            render.refreshed();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str, text: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("silens-instance-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        path
    }

    fn identity(app: &App, index: usize) -> *const () {
        let render = app.state[index].instance.as_ref().unwrap().render.as_ref();
        render as *const dyn crate::configure::Render as *const ()
    }

    #[test]
    fn each_tab_keeps_its_instance_when_the_active_tab_changes() {
        let mut app = crate::App::new();
        app.open(fixture("first.md", "# First\n"));
        app.ensure_instance();
        let first_index = app.active;
        let first = identity(&app, first_index);

        app.open(fixture("second.md", "# Second\n"));
        app.ensure_instance();
        assert_ne!(first_index, app.active);
        assert_ne!(identity(&app, app.active), first, "each open file has its own instance");

        app.focus_tab(first_index);
        app.ensure_instance();
        assert_eq!(identity(&app, first_index), first, "returning reuses the tab's instance");
        assert!(
            app.state[first_index + 1].instance.is_some(),
            "the inactive tab keeps its instance"
        );
    }

    #[test]
    fn choosing_another_configuration_releases_the_instance_at_the_switch() {
        let mut app = crate::App::new();
        app.open(fixture("switch.md", "# Switch\n"));
        app.ensure_instance();
        let index = app.active;
        assert!(app.state[index].instance.is_some());

        let plain = crate::CONFIGURES.iter().position(|one| one.name() == "默认").unwrap();
        app.choose_config(plain);
        assert!(
            app.state[index].instance.is_none(),
            "the old instance is gone at the switch, not at the next repaint"
        );
    }

    #[test]
    fn refreshing_keeps_the_same_instance_alive() {
        let mut app = crate::App::new();
        app.open(fixture("refresh.md", "# Refresh\n"));
        app.ensure_instance();
        let before = identity(&app, app.active);

        app.refresh_instance();
        assert_eq!(identity(&app, app.active), before);
    }

    #[test]
    fn closing_a_tab_drops_only_its_own_instance() {
        let mut app = crate::App::new();
        app.open(fixture("closed.md", "# Closed\n"));
        app.ensure_instance();
        app.open(fixture("kept.md", "# Kept\n"));
        app.ensure_instance();
        let kept = identity(&app, app.active);

        app.close(0);
        assert_eq!(app.tabs.len(), 1);
        assert_eq!(identity(&app, 0), kept);
    }

    #[test]
    fn releasing_an_instance_cancels_the_view_work_but_keeps_file_work() {
        let mut app = crate::App::new();
        app.open(fixture("work.md", "# Work\n"));
        let index = app.active;
        app.ensure_instance();
        app.state[index].edit.hash_job = Some(crate::app::job::Job::ready("hash", 42));
        app.state[index].view.outline_job =
            Some(crate::app::job::Job::ready("outline", Vec::new()));

        app.release_instance(index);
        assert!(app.state[index].instance.is_none());
        assert!(app.state[index].view.outline_job.is_none());
        let hash =
            app.state[index].edit.hash_job.as_mut().expect("file hash job outlives the view");
        assert_eq!(hash.poll(), crate::app::job::Polled::Done(42));
    }

    #[test]
    fn releasing_every_instance_cancels_all_view_work_but_keeps_file_work() {
        let mut app = crate::App::new();
        for name in ["one.md", "two.md"] {
            app.open(fixture(name, "# Work\n"));
            app.ensure_instance();
            let index = app.active;
            app.state[index].edit.hash_job = Some(crate::app::job::Job::ready("hash", 42));
            app.state[index].view.outline_job =
                Some(crate::app::job::Job::ready("outline", Vec::new()));
        }

        app.release_instances();
        for state in &mut app.state {
            assert!(state.instance.is_none());
            assert!(state.view.outline_job.is_none());
            let hash = state.edit.hash_job.as_mut().expect("file hash job survives");
            assert_eq!(hash.poll(), crate::app::job::Polled::Done(42));
        }
    }

    #[test]
    fn choosing_another_configuration_keeps_the_file_hash_and_history() {
        let mut app = crate::App::new();
        app.open(fixture("history.md", "abc"));
        app.ensure_instance();
        let index = app.active;
        let mut doc = crate::app::doc::Doc::new("abc".to_owned());
        doc.commit(0, &[crate::app::doc::TextEdit::new(0, 0, "x")]).expect("edit applies");
        app.state[index].edit.editor = Some(doc);
        app.state[index].edit.hash_job = Some(crate::app::job::Job::ready("hash", 42));
        let plain = crate::CONFIGURES.iter().position(|one| one.name() == "默认").unwrap();

        app.choose_config(plain);

        assert!(app.state[index].instance.is_none());
        assert!(app.state[index].edit.hash_job.is_some(), "a hash is file work, not view state");
        let doc = app.state[index].edit.editor.as_mut().expect("the document stays open");
        assert!(doc.undo(), "the undo history survives the configuration switch");
        assert_eq!(doc.text(), "abc");
    }

    mod instance_parameter_tests;
    mod session_state_tests;
    mod session_tests;
}
