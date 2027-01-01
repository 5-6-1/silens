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

    /// The active tab's plain key-layer state, when its configuration instance exists.
    pub(crate) fn session(&self) -> Option<&crate::configure::plain::session::PlainSession> {
        let instance = self.state.get(self.active)?.instance.as_ref()?;
        Some(&instance.session)
    }

    /// Mutable access to the active tab's plain key-layer state.
    pub(crate) fn session_mut(
        &mut self,
    ) -> Option<&mut crate::configure::plain::session::PlainSession> {
        let instance = self.state.get_mut(self.active)?.instance.as_mut()?;
        Some(&mut instance.session)
    }

    /// The active tab's language session, while it is leased and not checked out.
    pub(crate) fn lsp_session(&self) -> Option<&crate::lsp::LspSession> {
        let session = &self.state.get(self.active)?.instance.as_ref()?.lsp;
        (session.id != 0 && !session.checked_out).then_some(session)
    }

    /// The id of the active tab's language session, when it has one.
    pub(crate) fn lsp_session_id(&self) -> Option<u64> {
        self.lsp_session().map(|session| session.id)
    }

    /// Moves one tab's language session out for a handler that also needs `&mut App`.
    ///
    /// The tab keeps its lease and id in a marked placeholder, so releasing the tab while it is
    /// out still returns the lease, and a nested take cannot hand out the same session twice.
    pub(crate) fn take_lsp_session(&mut self, id: u64) -> Option<crate::lsp::LspSession> {
        let slot = self.state.lsp_session_mut(id)?;
        let session = std::mem::take(slot);
        *slot = crate::lsp::LspSession {
            id,
            lease: session.lease.clone(),
            checked_out: true,
            ..crate::lsp::LspSession::default()
        };
        Some(crate::lsp::LspSession { checked_out: true, ..session })
    }

    /// Returns a session taken by [`Self::take_lsp_session`] to its tab, found by id.
    pub(crate) fn put_lsp_session(&mut self, mut session: crate::lsp::LspSession) {
        session.checked_out = false;
        if let Some(slot) = self.state.lsp_session_slot_mut(session.id) {
            *slot = session;
        }
    }

    /// Run `work` with the active configuration instance's LSP interaction state. The state
    /// goes back to the tab when `work` returns, whichever path it takes.
    pub(crate) fn with_lsp_session<R>(
        &mut self, work: impl FnOnce(&mut Self, &mut crate::lsp::LspSession) -> R,
    ) -> Option<R> {
        let id = self.lsp_session_id()?;
        let mut session = self.take_lsp_session(id)?;
        let result = work(self, &mut session);
        self.put_lsp_session(session);
        Some(result)
    }

    /// Drop instance-level language interaction for documents a server stopped serving, or
    /// for every tab when the whole service was turned off.
    pub(crate) fn forget_lsp_interaction(&mut self, paths: &[std::path::PathBuf], all: bool) {
        for session in self.state.lsp_sessions_mut().filter(|session| !session.checked_out) {
            if all {
                session.forget_interaction();
            } else {
                for path in paths {
                    session.forget_path(path);
                }
            }
        }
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
        self.ensure_instance_for_with(index, |config, doc| configure(config).render(doc));
    }

    /// Create an instance through an injectable renderer factory, so tests can exercise the
    /// failure path even when every built-in configuration currently renders.
    pub(crate) fn ensure_instance_for_with(
        &mut self, index: usize,
        mut build: impl FnMut(
            usize,
            &silens::types::document::Document,
        ) -> Option<Box<dyn crate::configure::Render>>,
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
        let (config, failed_config, render) =
            match self.tabs.get(index).and_then(|doc| build(requested, doc)) {
                Some(render) => (requested, None, render),
                None if requested == PLAIN_CONFIG => {
                    report(self);
                    return;
                }
                None => {
                    let Some(render) =
                        self.tabs.get(index).and_then(|doc| build(PLAIN_CONFIG, doc))
                    else {
                        report(self);
                        return;
                    };
                    (PLAIN_CONFIG, Some(requested), render)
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
        let lsp = self.lsp.open_session(lsp_lease.clone());
        if let Some(state) = self.state.get_mut(index) {
            state.instance = Some(TabInstance {
                config,
                failed_config,
                render,
                session: crate::configure::plain::session::PlainSession::default(),
                lsp,
                values,
            });
        }
        if let Some(path) = lsp_lease {
            self.lsp.lease_document(path);
        }
    }

    /// Release one tab's instance: the configuration switch, reload, or rename path.
    pub(crate) fn release_instance(&mut self, index: usize) {
        self.cancel_tab_work(index);
        let lease = self
            .state
            .get(index)
            .and_then(|state| state.instance.as_ref())
            .and_then(|instance| instance.lsp.lease.clone());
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
