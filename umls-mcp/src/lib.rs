//! Model Context Protocol (MCP) server for the UMLS REST API.
//!
//! Provides tools for LLMs to search concepts, retrieve concept and atom details,
//! and navigate relationships and parent hierarchies.

/// Encapsulates the apis to retrieve UMLS atom children information.
pub mod children;

/// Streamable HTTP routing and transport configuration.
pub mod http;

/// MCP server implementation exposing tools for concept and relation retrieval.
pub mod server;
