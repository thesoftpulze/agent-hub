//! Agent model, registry, linker and runtimes. Independent of the web layer.

pub mod agent;
pub mod catalog;
pub mod error;
mod fs;
pub mod home;
mod linker;
mod lock;
pub mod manager;
pub mod mcp;
pub mod registry;
pub mod runtime;
pub mod store;
pub mod supervisor;
pub mod tool_server;

pub use agent::{Agent, Color, RuntimeKind};
pub use error::{Error, Result};
pub use home::Home;
pub use registry::Registry;
pub use store::Store;
pub use supervisor::Supervisor;
