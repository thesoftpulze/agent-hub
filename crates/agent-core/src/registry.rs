use std::io::ErrorKind;

use crate::agent::validate_name;
use crate::manager;
use crate::mcp::McpServer;
use crate::{Agent, Error, Home, Result, fs, linker, runtime};

/// The agent files and when each last changed, to notice edits made elsewhere.
pub type Fingerprint = Vec<(String, Option<std::time::SystemTime>)>;

/// Agents stored as plain files under the data folder.
#[derive(Debug, Clone)]
pub struct Registry {
    home: Home,
}

impl Registry {
    pub fn new(home: Home) -> Self {
        Self { home }
    }

    pub fn home(&self) -> &Home {
        &self.home
    }

    pub fn create(&self, agent: &Agent) -> Result<()> {
        self.validate(agent)?;

        self.home.create()?;
        fs::create_dir_all(&self.home.agents_dir())?;
        let dir = self.home.agent_dir(&agent.name);
        std::fs::create_dir(&dir).map_err(|e| match e.kind() {
            ErrorKind::AlreadyExists => Error::AgentExists(agent.name.clone()),
            _ => Error::io(&dir)(e),
        })?;
        let instructions = if agent.is_main() {
            manager::INSTRUCTIONS.to_owned()
        } else {
            format!(
                "# {}\n\nYou are {}. Role: {}\n",
                agent.name, agent.name, agent.role
            )
        };
        fs::write_if_changed(&self.home.instructions_file(&agent.name), &instructions)?;
        self.save(agent)
    }

    /// Changes whenever an agent is created, deleted or edited, by any process.
    pub fn fingerprint(&self) -> Fingerprint {
        let Ok(entries) = self.home.agents_dir().read_dir() else {
            return Vec::new();
        };
        let modified = |path: std::path::PathBuf| path.metadata().and_then(|m| m.modified()).ok();
        let mut files: Vec<_> = entries
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .flat_map(|name| {
                [
                    self.home.agent_file(&name),
                    self.home.instructions_file(&name),
                ]
            })
            .map(|path| (path.display().to_string(), modified(path)))
            .collect();
        files.sort();
        files
    }

    /// Leaves out agents whose files can't be read; see [`broken`](Self::broken).
    pub fn list(&self) -> Result<Vec<Agent>> {
        let agents = self.read_all()?.into_iter();
        Ok(agents.filter_map(|(_, agent)| agent.ok()).collect())
    }

    /// Agents that can't be used until their files are fixed, and why.
    pub fn broken(&self) -> Result<Vec<(String, Error)>> {
        let agents = self.read_all()?.into_iter();
        Ok(agents
            .filter_map(|(name, agent)| Some((name, agent.err()?)))
            .collect())
    }

    fn read_all(&self) -> Result<Vec<(String, Result<Agent>)>> {
        let dir = self.home.agents_dir();
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut agents = Vec::new();
        for entry in dir.read_dir().map_err(Error::io(&dir))? {
            let name = entry.map_err(Error::io(&dir))?.file_name();
            if let Some(name) = name.to_str()
                && self.home.agent_file(name).is_file()
            {
                agents.push((name.to_owned(), self.get(name)));
            }
        }
        agents.sort_by(|(a, _), (b, _)| a.cmp(b));
        Ok(agents)
    }

    pub fn get(&self, name: &str) -> Result<Agent> {
        validate_name(name)?;
        let path = self.home.agent_file(name);
        if !path.is_file() {
            return Err(Error::AgentNotFound(name.to_owned()));
        }
        let agent: Agent = fs::read_yaml(&path)?;
        if agent.name != name {
            return Err(Error::invalid_file(
                &path,
                format!("name is '{}' but the folder is '{name}'", agent.name),
            ));
        }
        Ok(agent)
    }

    /// Replaces the definition of an existing agent.
    pub fn update(&self, agent: &Agent) -> Result<()> {
        self.check_exists(&agent.name)?;
        self.validate(agent)?;
        self.save(agent)
    }

    pub fn instructions(&self, name: &str) -> Result<String> {
        self.check_exists(name)?;
        let path = self.home.instructions_file(name);
        std::fs::read_to_string(&path).map_err(Error::io(&path))
    }

    pub fn set_instructions(&self, name: &str, text: &str) -> Result<()> {
        self.check_exists(name)?;
        fs::write_if_changed(&self.home.instructions_file(name), text)
    }

    /// Passes for agents whose `agent.yaml` is broken, so they can still be deleted.
    pub fn check_exists(&self, name: &str) -> Result<()> {
        validate_name(name)?;
        if self.home.agent_dir(name).is_dir() {
            Ok(())
        } else {
            Err(Error::AgentNotFound(name.to_owned()))
        }
    }

    /// Deletes the agent's folder. A custom workspace outside it is left alone.
    /// [`Supervisor::delete`](crate::Supervisor::delete) also removes its history.
    pub fn delete(&self, name: &str) -> Result<()> {
        self.check_exists(name)?;
        let dir = self.home.agent_dir(name);
        std::fs::remove_dir_all(&dir).map_err(Error::io(&dir))
    }

    pub fn link_skill(&self, agent: &str, skill: &str) -> Result<Agent> {
        self.change(agent, |agent| agent.skills.insert(skill.to_owned()))
    }

    pub fn unlink_skill(&self, agent: &str, skill: &str) -> Result<Agent> {
        self.revoke(agent, |agent| agent.skills.remove(skill))
    }

    pub fn allow_mcp(&self, agent: &str, server: &str) -> Result<Agent> {
        self.change(agent, |agent| agent.mcp.insert(server.to_owned()))
    }

    pub fn deny_mcp(&self, agent: &str, server: &str) -> Result<Agent> {
        self.revoke(agent, |agent| agent.mcp.remove(server))
    }

    /// Validates the agent and brings its workspace, links and generated config up to
    /// date, so edits made directly to the files take effect.
    pub fn sync(&self, agent: &Agent) -> Result<()> {
        self.validate(agent)?;
        if agent.workspace.is_none() {
            fs::create_dir_all(&self.home.default_workspace(&agent.name))?;
        }
        runtime::for_kind(agent.runtime).configure(&self.home, agent)
    }

    pub(crate) fn change<T>(
        &self,
        name: &str,
        change: impl FnOnce(&mut Agent) -> T,
    ) -> Result<Agent> {
        let mut agent = self.get(name)?;
        change(&mut agent);
        self.update(&agent)?;
        Ok(agent)
    }

    /// Takes access away. Works even if something else the agent uses is missing; its
    /// config is then brought up to date before its next turn.
    pub(crate) fn revoke<T>(
        &self,
        name: &str,
        change: impl FnOnce(&mut Agent) -> T,
    ) -> Result<Agent> {
        let mut agent = self.get(name)?;
        change(&mut agent);
        if self.validate(&agent).is_ok() {
            self.save(&agent)?;
        } else {
            fs::write_yaml(&self.home.agent_file(name), &agent)?;
        }
        Ok(agent)
    }

    fn save(&self, agent: &Agent) -> Result<()> {
        fs::write_yaml(&self.home.agent_file(&agent.name), agent)?;
        self.sync(agent)
    }

    /// Passes if [`create`](Self::create) would accept the agent right now.
    pub(crate) fn check_new(&self, agent: &Agent) -> Result<()> {
        self.validate(agent)?;
        if self.home.agent_dir(&agent.name).exists() {
            return Err(Error::AgentExists(agent.name.clone()));
        }
        Ok(())
    }

    pub(crate) fn validate(&self, agent: &Agent) -> Result<()> {
        validate_name(&agent.name)?;
        if agent.is_main()
            && !(agent.skills.is_empty() && agent.mcp.is_empty() && agent.workspace.is_none())
        {
            return Err(Error::MainAgentLimits);
        }
        if let Some(workspace) = &agent.workspace
            && !(workspace.is_absolute() && workspace.is_dir())
        {
            return Err(Error::InvalidWorkspace(workspace.clone()));
        }
        for skill in &agent.skills {
            linker::check_skill(&self.home, skill)?;
        }
        for server in &agent.mcp {
            McpServer::load(&self.home, server)?;
        }
        Ok(())
    }
}
