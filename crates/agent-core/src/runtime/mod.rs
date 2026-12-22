mod claude_code;
mod opencode;
mod process;

use std::path::Path;
use std::pin::Pin;

use tokio::sync::mpsc;

pub use claude_code::ClaudeCode;
pub use opencode::OpenCode;

use crate::store::ToolCall;
use crate::{Agent, Home, Result, RuntimeKind};

/// The name the main agent sees for the hub's own tools.
const HUB_SERVER: &str = "agent-hub";

/// A CLI that runs agents.
pub trait Runtime {
    /// Writes the agent's links and config in the form this runtime reads.
    fn configure(&self, home: &Home, agent: &Agent) -> Result<()>;

    /// Starts one turn, continuing `session` if given. The main agent also needs the
    /// socket that offers its `tools`. Must be called inside a Tokio runtime. Closing or
    /// dropping the returned stream cancels the turn. A closed stream ends once the CLI
    /// has stopped.
    fn send(
        &self,
        home: &Home,
        agent: &Agent,
        message: &str,
        session: Option<&str>,
        tools: Option<&Path>,
    ) -> Result<EventStream>;

    fn info(&self, home: &Home) -> InfoFuture;
}

/// What a runtime offers right now.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct RuntimeInfo {
    pub providers: Vec<Provider>,
    pub models: Vec<Model>,
}

/// A provider the runtime is signed in to.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Provider {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Model {
    pub provider: String,
    pub name: String,
}

pub type InfoFuture = Pin<Box<dyn Future<Output = Result<RuntimeInfo>> + Send>>;

pub type EventStream = mpsc::Receiver<Event>;

/// Every stream ends with exactly one `Done` or `Error`, unless it is cancelled.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Session(String),
    /// Part of a reply while it is being written. Shown live, never saved: the whole reply
    /// follows as `Text`.
    TextDelta(String),
    Text(String),
    ToolCall(ToolCall),
    Done,
    Error(String),
}

pub fn for_kind(kind: RuntimeKind) -> Box<dyn Runtime> {
    match kind {
        RuntimeKind::OpenCode => Box::new(OpenCode::default()),
        RuntimeKind::ClaudeCode => Box::new(ClaudeCode::default()),
    }
}
