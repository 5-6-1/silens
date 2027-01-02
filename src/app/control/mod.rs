//! The ways in from outside: the command channel, MCP, file loading and background jobs.
//!
//! The group re-exports its parent so a file here keeps saying `super::doc`, and the parent
//! re-exports the group so the rest of the crate keeps its old names (`crate::app::op`).

/// The parent's names, so a file here keeps the paths it was moved with.
use super::*;

#[path = "state/backup.rs"]
pub(crate) mod backup;
#[path = "files/bench.rs"]
pub(crate) mod bench;
#[path = "state/big_load.rs"]
pub(crate) mod big_load;
#[path = "protocol/control_cmds.rs"]
pub(crate) mod control_cmds;
#[path = "protocol/control_keys.rs"]
pub(crate) mod control_keys;
#[path = "protocol/control_read.rs"]
pub(crate) mod control_read;
#[path = "protocol/external.rs"]
pub(crate) mod external;
#[path = "files/files.rs"]
pub(crate) mod files;
#[path = "files/folder_replace.rs"]
pub(crate) mod folder_replace;
#[path = "files/folder_search.rs"]
pub(crate) mod folder_search;
#[path = "files/gpu.rs"]
pub(crate) mod gpu;
#[path = "state/load_guard.rs"]
pub(crate) mod load_guard;
pub(crate) use crate::job;
#[path = "state/load_stream.rs"]
pub(crate) mod load_stream;
#[path = "protocol/op.rs"]
pub(crate) mod op;
#[path = "protocol/op_body.rs"]
pub(crate) mod op_body;
#[path = "protocol/op_run.rs"]
pub(crate) mod op_run;
#[path = "protocol/perf.rs"]
pub(crate) mod perf;
#[path = "files/rename.rs"]
pub(crate) mod rename;
#[path = "state/save_all.rs"]
pub(crate) mod save_all;
#[path = "state/stall.rs"]
pub(crate) mod stall;
#[path = "files/startup.rs"]
pub(crate) mod startup;
#[path = "state/watch.rs"]
pub(crate) mod watch;
