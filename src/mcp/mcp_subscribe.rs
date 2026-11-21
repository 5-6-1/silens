//! Which resources a host asked to be told about.
//!
//! MCP lets a client subscribe to a resource URI; a server that pushes anyway is noise the client
//! has to filter. The set lives here, behind an `Arc<Mutex<..>>` shared by the reading thread (which
//! answers `resources/subscribe`) and the polling one (which decides whether to send).

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

/// The resources this server can tell a host about.
pub(crate) const KNOWN: &[&str] =
    &["justopen://tabs", "justopen://active", "justopen://text", "justopen://matches"];

/// The set of subscriptions, shared between the two threads.
#[derive(Clone, Default)]
pub(crate) struct Subscriptions {
    set: Arc<Mutex<HashSet<String>>>,
}

impl Subscriptions {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Add one, refusing a uri nobody offers.
    pub(crate) fn add(&self, uri: &str) -> Result<(), String> {
        self.change(uri, true)
    }

    /// Remove one; removing what was never added is not an error, the protocol says so.
    pub(crate) fn remove(&self, uri: &str) -> Result<(), String> {
        self.change(uri, false)
    }

    fn change(&self, uri: &str, add: bool) -> Result<(), String> {
        if !KNOWN.contains(&uri) {
            return Err(format!("没有这个资源：{uri}"));
        }
        let Ok(mut set) = self.set.lock() else {
            return Err("订阅表被别的线程占着".to_owned());
        };
        if add {
            set.insert(uri.to_owned());
        } else {
            set.remove(uri);
        }
        Ok(())
    }

    /// Whether this change is worth a notification, and about which uri.
    pub(crate) fn told(&self, reason: &str) -> Option<&'static str> {
        let uri = uri_of(reason);
        let asked = self.set.lock().map(|set| set.contains(uri)).unwrap_or(false);
        asked.then_some(uri)
    }

    #[cfg(test)]
    fn holds(&self, uri: &str) -> bool {
        self.set.lock().map(|set| set.contains(uri)).unwrap_or(false)
    }
}

/// Which resource a reason describes: a tab switch is about the active tab, anything else about the
/// list.
pub(crate) fn uri_of(reason: &str) -> &'static str {
    if reason == "active_changed" { "justopen://active" } else { "justopen://tabs" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_subscribed_uri_is_the_only_one_told_about() {
        let subscriptions = Subscriptions::new();
        assert_eq!(subscriptions.told("active_changed"), None, "subscribed to nothing");
        subscriptions.add("justopen://active").expect("a known uri");
        assert_eq!(subscriptions.told("active_changed"), Some("justopen://active"));
        assert_eq!(subscriptions.told("dirty_changed"), None, "the tab list was not asked for");
        subscriptions.add("justopen://tabs").expect("a known uri");
        assert_eq!(subscriptions.told("dirty_changed"), Some("justopen://tabs"));
    }

    #[test]
    fn subscribing_remembers_the_uri_and_an_unknown_one_is_refused() {
        let subscriptions = Subscriptions::new();
        subscriptions.add("justopen://tabs").expect("a known uri");
        assert!(subscriptions.holds("justopen://tabs"));
        let refused = subscriptions.add("justopen://nope").expect_err("not offered");
        assert_eq!(refused, "没有这个资源：justopen://nope");
        subscriptions.remove("justopen://tabs").expect("a known uri");
        assert!(!subscriptions.holds("justopen://tabs"), "unsubscribed");
    }
}
