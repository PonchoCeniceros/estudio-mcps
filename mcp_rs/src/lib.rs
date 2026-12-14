//
// la libreria del proyecto: todo lo que comparten los transportes.
// src/main.rs (stdio) y examples/http.rs (HTTP) la usan como `mcp_rs::...`
//
pub mod domain;
pub mod params;
pub mod server;

pub use server::Server;
