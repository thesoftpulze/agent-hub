use std::io;
use std::path::{Path, PathBuf};

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(
        "invalid name '{0}': use 1-64 lowercase letters, digits, '-' or '_', starting with a letter or digit"
    )]
    InvalidName(String),
    #[error("could not find your home folder; set AGENT_HUB_HOME")]
    NoHomeFolder,
    #[error("agent '{0}' already exists")]
    AgentExists(String),
    #[error("agent '{0}' not found")]
    AgentNotFound(String),
    #[error("agent '{0}' is stopped")]
    AgentStopped(String),
    #[error("'{0}' is working in a terminal; press Ctrl-C there to stop it")]
    BusyElsewhere(String),
    #[error("the main agent can't have skills, MCP servers or its own choice of workspace")]
    MainAgentLimits,
    #[error("this question is no longer waiting for an answer")]
    NotWaiting,
    #[error("{0}")]
    Tool(String),
    #[error("{0}")]
    Turn(String),
    #[error("{0}")]
    Runtime(String),
    #[error("hub.db: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("skill '{name}' not found: expected {path}")]
    UnknownSkill { name: String, path: PathBuf },
    #[error("MCP server '{name}' not found: expected {path}")]
    UnknownMcpServer { name: String, path: PathBuf },
    #[error("workspace {0} must be an absolute path to an existing folder")]
    InvalidWorkspace(PathBuf),
    #[error("{path}: {message}")]
    InvalidFile { path: PathBuf, message: String },
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("could not start '{program}': {source}")]
    RuntimeStart { program: String, source: io::Error },
}

impl Error {
    pub(crate) fn io(path: &Path) -> impl FnOnce(io::Error) -> Error + '_ {
        move |source| Error::Io {
            path: path.to_owned(),
            source,
        }
    }

    pub(crate) fn invalid_file(path: &Path, message: impl ToString) -> Error {
        Error::InvalidFile {
            path: path.to_owned(),
            message: message.to_string(),
        }
    }
}
