use std::path::{Path, PathBuf};

use crate::{Error, Result, fs};

/// The Agent Hub data folder, `~/.agent-hub` by default.
#[derive(Debug, Clone)]
pub struct Home {
    root: PathBuf,
}

impl Home {
    pub fn new(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref();
        let root = std::path::absolute(root).map_err(Error::io(root))?;
        Ok(Self { root })
    }

    /// Opens `root`, or `~/.agent-hub` if there is none.
    pub fn locate(root: Option<PathBuf>) -> Result<Self> {
        let root = match root {
            Some(root) => root,
            None => std::env::home_dir()
                .ok_or(Error::NoHomeFolder)?
                .join(".agent-hub"),
        };
        Self::new(root)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Creates the data folder. It holds chats and keys, so only this user may open it.
    pub(crate) fn create(&self) -> Result<()> {
        fs::create_private_dir(&self.root)
    }

    pub fn agents_dir(&self) -> PathBuf {
        self.root.join("agents")
    }

    pub fn agent_dir(&self, agent: &str) -> PathBuf {
        self.agents_dir().join(agent)
    }

    pub fn agent_file(&self, agent: &str) -> PathBuf {
        self.agent_dir(agent).join("agent.yaml")
    }

    pub fn instructions_file(&self, agent: &str) -> PathBuf {
        self.agent_dir(agent).join("AGENTS.md")
    }

    pub fn default_workspace(&self, agent: &str) -> PathBuf {
        self.agent_dir(agent).join("workspace")
    }

    pub fn lock_file(&self, agent: &str) -> PathBuf {
        self.agent_dir(agent).join("lock")
    }

    /// Locked while the turn is waiting or running, by the process that will finish it.
    pub(crate) fn turn_file(&self, agent: &str, turn: i64) -> PathBuf {
        self.agent_dir(agent).join("turns").join(turn.to_string())
    }

    pub fn database_file(&self) -> PathBuf {
        self.root.join("hub.db")
    }

    /// Config for running opencode outside any agent, such as to list models.
    pub(crate) fn opencode_dir(&self) -> PathBuf {
        self.root.join("runtimes/opencode")
    }

    pub fn skills_dir(&self) -> PathBuf {
        self.root.join("shared/skills")
    }

    pub fn mcp_dir(&self) -> PathBuf {
        self.root.join("shared/mcp")
    }

    pub fn skill_dir(&self, skill: &str) -> PathBuf {
        self.skills_dir().join(skill)
    }

    pub fn mcp_file(&self, server: &str) -> PathBuf {
        self.mcp_dir().join(format!("{server}.yaml"))
    }
}
