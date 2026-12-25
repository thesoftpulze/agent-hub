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
    /// Why some MCP server files can't be used.
    problems: Vec<String>,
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
    let mut mcp = Vec::new();
    let mut problems = Vec::new();
    for (name, server) in catalog::mcp_servers(home).map_err(shown)? {
        match server {
            Ok(server) => mcp.push(Server::new(name, server)),
            Err(error) => problems.push(error.to_string()),
        }
    }
    Ok(Json(Library {
        skills: catalog::skills(home).map_err(shown)?,
        mcp,
        problems,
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
