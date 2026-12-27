//! Draining worker events and shutdown for the language host.

use super::LspHost;
use super::client::{Client, Status};
use super::transport::Event;
use std::path::Path;

impl LspHost {
    pub(crate) fn active_status(&self, path: Option<&Path>) -> Option<&Client> {
        path.and_then(|path| self.status_for(path))
    }

    /// Returns true when the worker is gone and the client should be removed.
    pub(super) fn handle_event(
        &mut self, index: usize, event: Event, app: &mut crate::App,
    ) -> bool {
        match event {
            Event::Stderr(line) => {
                if !line.trim().is_empty() {
                    let log = &mut self.clients[index].log;
                    if log.last() != Some(&line) {
                        log.push(line);
                        if log.len() > 80 {
                            log.remove(0);
                        }
                    }
                }
                false
            }
            Event::Closed(raw_reason) => {
                let client = &mut self.clients[index];
                let code = client.child.try_wait().ok().flatten().and_then(|s| s.code());
                let name = client.command.clone();
                // Keep the transport's own explanation only when stderr had nothing to say.
                if client.log.is_empty() && !raw_reason.trim().is_empty() {
                    client.log.push(raw_reason);
                }
                let reason = crate::i18n::t("lsp-failure-unexpected");
                let mut message = crate::i18n::tf(
                    "lsp-notice-stopped",
                    &[
                        ("name", crate::i18n::Val::Str(name)),
                        ("reason", crate::i18n::Val::Text(&reason)),
                    ],
                );
                if let Some(code) = code {
                    message.push_str(&crate::i18n::tf(
                        "lsp-notice-exit-code",
                        &[("code", crate::i18n::Val::Num(code as f64))],
                    ));
                }
                client.status = Status::Failed;
                client.message = reason;
                // No reply can arrive on a closed pipe; drop the waits before a later timeout
                // can replace the friendly failure with a stale request name.
                client.pending.clear();
                self.say(message, true);
                true
            }
            Event::Message(message) => {
                super::events::handle(self, index, message, app);
                false
            }
        }
    }

    pub(crate) fn log_line(&mut self, line: String) {
        self.log.push(line);
        if self.log.len() > 120 {
            self.log.remove(0);
        }
    }

    pub(crate) fn shutdown(&mut self) {
        for client in &mut self.clients {
            client.shutdown();
        }
    }
}
