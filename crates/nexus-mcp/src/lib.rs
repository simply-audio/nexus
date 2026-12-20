//! Nexus MCP Server: exposes Nexus plugin hosting, sampling, and state tools
//! over the Model Context Protocol (MCP) to AI coding agents.

pub mod server;
pub mod standalone;

pub use server::{DEFAULT_PORT, NexusMcpHandler, serve_http, serve_stdio};
pub use standalone::{StandaloneHost, create_standalone_registry, spawn_standalone_worker};
