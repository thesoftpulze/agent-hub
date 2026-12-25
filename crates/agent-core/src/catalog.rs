//! The shared skills and MCP servers that can be granted to agents.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::agent::validate_name;
use crate::mcp::McpServer;
use crate::{Error, Home, Result, linker};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Skill {
    pub name: String,
    pub description: String,
}

#[derive(Default, Deserialize)]
struct FrontMatter {
    #[serde(default)]
    description: String,
}

/// Skills with an unreadable header are listed without a description.
pub fn skills(home: &Home) -> Result<Vec<Skill>> {
    let mut skills = Vec::new();
    for path in files_in(&home.skills_dir())? {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if linker::check_skill(home, name).is_ok() {
            skills.push(Skill {
                name: name.to_owned(),
                description: description(&skill_text(home, name).unwrap_or_default()),
            });
        }
    }
    skills.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(skills)
}

/// The skill's `SKILL.md`.
pub fn skill_text(home: &Home, name: &str) -> Result<String> {
    linker::check_skill(home, name)?;
    let path = home.skill_dir(name).join("SKILL.md");
    std::fs::read_to_string(&path).map_err(Error::io(&path))
}

/// Every server file, including those that can't be read.
pub fn mcp_servers(home: &Home) -> Result<Vec<(String, Result<McpServer>)>> {
    let mut servers = Vec::new();
    for path in files_in(&home.mcp_dir())? {
        if path
            .extension()
            .is_some_and(|extension| extension == "yaml")
            && let Some(name) = path.file_stem().and_then(|name| name.to_str())
            && validate_name(name).is_ok()
        {
            servers.push((name.to_owned(), McpServer::load(home, name)));
        }
    }
    servers.sort_by(|(a, _), (b, _)| a.cmp(b));
    Ok(servers)
}

fn files_in(dir: &Path) -> Result<Vec<PathBuf>> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    dir.read_dir()
        .map_err(Error::io(dir))?
        .map(|entry| Ok(entry.map_err(Error::io(dir))?.path()))
        .collect()
}

fn description(text: &str) -> String {
    text.strip_prefix("---")
        .and_then(|rest| rest.split_once("\n---"))
        .and_then(|(header, _)| serde_saphyr::from_str::<FrontMatter>(header).ok())
        .unwrap_or_default()
        .description
}
