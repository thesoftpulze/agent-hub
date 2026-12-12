use std::path::PathBuf;

use agent_core::Supervisor;
use agent_core::catalog::{self, Skill};
use agent_core::mcp::McpServer;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

use super::error::shown;

#[derive(Serialize)]
pub struct Library {
    skills: Vec<Skill>,
    mcp: Vec<Server>,
    skills_dir: PathBuf,
    mcp_dir: PathBuf,
}

/// Leaves out values that may hold secrets.
#[derive(Serialize)]
pub struct Server {
    name: String,
    transport: &'static str,
    target: String,
    /// Names of the environment variables or headers it is given.
    settings: Vec<String>,
}

impl Server {
    fn new(name: String, server: McpServer) -> Self {
        match server {
            McpServer::Local { command, env } => Self {
                name,
                transport: "local",
                target: command.join(" "),
                settings: env.into_keys().collect(),
            },
            McpServer::Remote { url, headers } => Self {
                name,
                transport: "remote",
                target: url,
                settings: headers.into_keys().collect(),
            },
        }
    }
}

pub async fn index(hub: Inject<Supervisor>) -> laravel::Result<Json<Library>> {
    let home = hub.registry().home();
    let servers = catalog::mcp_servers(home).map_err(shown)?;
    Ok(Json(Library {
        skills: catalog::skills(home).map_err(shown)?,
        mcp: servers
            .into_iter()
            .map(|(name, server)| Server::new(name, server))
            .collect(),
        skills_dir: home.skills_dir(),
        mcp_dir: home.mcp_dir(),
    }))
}

pub async fn skill(
    hub: Inject<Supervisor>,
    Params(name): Params<String>,
) -> laravel::Result<Json<Value>> {
    let text = catalog::skill_text(hub.registry().home(), &name).map_err(shown)?;
    Ok(Json(json!({ "text": text })))
}
