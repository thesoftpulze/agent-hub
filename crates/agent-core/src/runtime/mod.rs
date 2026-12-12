mod opencode;

use std::pin::Pin;

use tokio::sync::mpsc;

pub use opencode::OpenCode;

use crate::store::ToolCall;
use crate::{Agent, Home, Result, RuntimeKind};

/// A CLI that runs agents.
pub trait Runtime {
    /// Writes the agent's links and config in the form this runtime reads.
    fn configure(&self, home: &Home, agent: &Agent) -> Result<()>;

    /// Starts one turn, continuing `session` if given. Must be called inside a Tokio
    /// runtime. Dropping the returned stream cancels the turn.
    fn send(
        &self,
        home: &Home,
        agent: &Agent,
        message: &str,
        session: Option<&str>,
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

/// Every stream ends with exactly one `Done` or `Error`.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Session(String),
    Text(String),
    ToolCall(ToolCall),
    Done,
    Error(String),
}

pub fn for_kind(kind: RuntimeKind) -> Box<dyn Runtime> {
    match kind {
        RuntimeKind::OpenCode => Box::new(OpenCode::default()),
    }
}
