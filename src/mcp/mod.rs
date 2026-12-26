//! The MCP server: the tool table and the JSON that carries it.
//!
//! The crate root re-exports this group so `crate::mcp` keeps meaning the server and names from the
//! former `mcp.rs` still resolve here. Submodules retain their paths beneath the group.

/// The server keeps the group's name: `mcp::mcp` is "the MCP server".
#[allow(clippy::module_inception)]
pub(crate) mod mcp;
pub(crate) mod mcp_json;
pub(crate) mod mcp_subscribe;
pub(crate) mod mcp_tools;

/// `crate::mcp` used to be the file `mcp.rs`, so its names must keep resolving from here.
pub(crate) use self::mcp::*;
