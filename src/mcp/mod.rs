//! The MCP server: the tool table and the JSON that carries it.
//!
//! The group re-exports its parent so a file here keeps the paths it was moved with, and the crate
//! root re-exports the group so `crate::mcp` keeps meaning the server.

/// The server keeps the group's name: `mcp::mcp` is "the MCP server".
#[allow(clippy::module_inception)]
pub(crate) mod mcp;
pub(crate) mod mcp_json;
pub(crate) mod mcp_subscribe;
pub(crate) mod mcp_tools;

/// `crate::mcp` used to be the file `mcp.rs`, so its names must keep resolving from here.
pub(crate) use self::mcp::*;
