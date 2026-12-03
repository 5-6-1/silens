//! The ways in from outside: the command channel, MCP, file loading and background jobs.
//!
//! The group re-exports its parent so a file here keeps saying `super::doc`, and the parent
//! re-exports the group so the rest of the crate keeps its old names (`crate::app::op`).

/// The parent's names, so a file here keeps the paths it was moved with.
use super::*;

pub(crate) mod backup;
pub(crate) mod bench;
pub(crate) mod big_load;
pub(crate) mod control_cmds;
pub(crate) mod control_keys;
pub(crate) mod control_read;
pub(crate) mod external;
pub(crate) mod files;
pub(crate) mod folder_replace;
pub(crate) mod folder_search;
pub(crate) mod gpu;
pub(crate) mod job;
pub(crate) mod load_stream;
pub(crate) mod op;
pub(crate) mod op_body;
pub(crate) mod op_run;
pub(crate) mod perf;
pub(crate) mod rename;
pub(crate) mod save_all;
pub(crate) mod stall;
pub(crate) mod startup;
pub(crate) mod watch;
