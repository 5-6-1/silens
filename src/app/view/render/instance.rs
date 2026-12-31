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
        self.ensure_instance_for_with(index, |config, doc| {
            configure(config).render_with_session(doc)
        });
    }

    /// Create an instance through an injectable renderer factory, so tests can exercise the
    /// failure path even when every built-in configuration currently renders.
    pub(crate) fn ensure_instance_for_with(
        &mut self, index: usize,
        mut build: impl FnMut(
            usize,
            &silens::types::document::Document,
        ) -> Option<(
            Box<dyn crate::configure::Render>,
            crate::configure::plain::session::SharedSession,
        )>,
    ) {
        let requested = self.resolved_config_for(index);
        let already = self.state.get(index).and_then(|state| state.instance.as_ref()).is_some_and(
            |instance| instance.config == requested || instance.failed_config == Some(requested),
        );
        if already {
            return;
        }
        // The old instance is dropped before the new one is asked for: a configuration switch
        // must not let the previous instance live on beside its replacement.
        self.cancel_tab_work(index);
        if let Some(state) = self.state.get_mut(index) {
            state.instance = None;
        }
        let failed_name = configure(requested).name();
        let report = |app: &mut Self| {
            app.notice_error(crate::i18n::tf(
                "config-instance-fallback",
                &[("name", crate::i18n::Val::Text(failed_name))],
            ));
        };
        let (config, failed_config, render, session) =
            match self.tabs.get(index).and_then(|doc| build(requested, doc)) {
                Some((render, session)) => (requested, None, render, session),
                None if requested == PLAIN_CONFIG => {
                    report(self);
                    return;
                }
                None => {
                    let Some((render, session)) =
                        self.tabs.get(index).and_then(|doc| build(PLAIN_CONFIG, doc))
                    else {
                        report(self);
                        return;
                    };
                    (PLAIN_CONFIG, Some(requested), render, session)
                }
            };
        if failed_config.is_some() {
            report(self);
        }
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
            state.instance = Some(TabInstance {
                config,
                failed_config,
                render,
                session,
                lsp_lease: lsp_lease.clone(),
                values,
            });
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
    pub(crate) fn cancel_tab_work(&mut self, index: usize) {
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
#[path = "instance/tests.rs"]
mod tests;
