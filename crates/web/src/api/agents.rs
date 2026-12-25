use std::collections::BTreeSet;
use std::path::PathBuf;

use agent_core::store::Entry;
use agent_core::supervisor::Status;
use agent_core::{Agent, Color, RuntimeKind, Supervisor};
use laravel::http::NoContent;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use super::error::shown;
use super::{body, limit};

type Hub = Inject<Supervisor>;

#[derive(Serialize)]
pub struct AgentSummary {
    #[serde(flatten)]
    agent: Agent,
    status: Status,
}

#[derive(Serialize)]
pub struct AgentDetails {
    #[serde(flatten)]
    summary: AgentSummary,
    instructions: String,
    workspace_dir: PathBuf,
}

#[derive(Deserialize)]
struct AgentInput {
    role: String,
    color: Color,
    runtime: RuntimeKind,
    provider: String,
    model: String,
    workspace: Option<PathBuf>,
    skills: BTreeSet<String>,
    mcp: BTreeSet<String>,
    instructions: String,
}

#[derive(Deserialize)]
struct NewAgent {
    name: String,
    #[serde(flatten)]
    input: AgentInput,
}

#[derive(Deserialize)]
struct Message {
    text: String,
}

#[derive(Serialize)]
pub struct Sent {
    turn: i64,
}

impl AgentInput {
    /// Returns the agent and its instructions.
    fn named(self, name: String) -> (Agent, String) {
        let agent = Agent {
            name,
            role: self.role,
            color: self.color,
            runtime: self.runtime,
            provider: self.provider,
            model: self.model,
            workspace: self.workspace,
            skills: self.skills,
            mcp: self.mcp,
        };
        (agent, self.instructions)
    }
}

fn summary(hub: &Supervisor, agent: Agent) -> AgentSummary {
    AgentSummary {
        status: hub.status(&agent.name),
        agent,
    }
}

fn details(hub: &Supervisor, name: &str) -> laravel::Result<Json<AgentDetails>> {
    let agent = hub.registry().get(name).map_err(shown)?;
    Ok(Json(AgentDetails {
        instructions: hub.registry().instructions(name).map_err(shown)?,
        workspace_dir: agent.workspace_dir(hub.registry().home()),
        summary: summary(hub, agent),
    }))
}

pub async fn index(hub: Hub) -> laravel::Result<Json<Vec<AgentSummary>>> {
    let agents = hub.registry().list().map_err(shown)?;
    Ok(Json(
        agents
            .into_iter()
            .map(|agent| summary(&hub, agent))
            .collect(),
    ))
}

#[derive(Serialize)]
pub struct Broken {
    name: String,
    error: String,
}

/// Agents whose files have to be fixed before they can be used.
pub async fn broken(hub: Hub) -> laravel::Result<Json<Vec<Broken>>> {
    let agents = hub.registry().broken().map_err(shown)?.into_iter();
    Ok(Json(
        agents
            .map(|(name, error)| Broken {
                name,
                error: error.to_string(),
            })
            .collect(),
    ))
}

pub async fn show(hub: Hub, Params(name): Params<String>) -> laravel::Result<Json<AgentDetails>> {
    details(&hub, &name)
}

/// Blank instructions leave the starter text in place.
pub async fn store(hub: Hub, request: Request) -> laravel::Result<Json<AgentDetails>> {
    let NewAgent { name, input } = body(&request)?;
    let (agent, instructions) = input.named(name);
    hub.registry().create(&agent).map_err(shown)?;
    if !instructions.trim().is_empty() {
        hub.registry()
            .set_instructions(&agent.name, &instructions)
            .map_err(shown)?;
    }
    details(&hub, &agent.name)
}

pub async fn update(
    hub: Hub,
    Params(name): Params<String>,
    request: Request,
) -> laravel::Result<Json<AgentDetails>> {
    let (agent, instructions) = body::<AgentInput>(&request)?.named(name);
    hub.registry().update(&agent).map_err(shown)?;
    hub.registry()
        .set_instructions(&agent.name, &instructions)
        .map_err(shown)?;
    details(&hub, &agent.name)
}

pub async fn destroy(hub: Hub, Params(name): Params<String>) -> laravel::Result<NoContent> {
    hub.delete(&name).await.map_err(shown)?;
    Ok(NoContent)
}

pub async fn history(
    hub: Hub,
    Params(name): Params<String>,
    request: Request,
) -> laravel::Result<Json<Vec<Entry>>> {
    hub.registry().check_exists(&name).map_err(shown)?;
    let limit = limit(&request).await?;
    Ok(Json(hub.store().history(&name, limit).map_err(shown)?))
}

pub async fn send(
    hub: Hub,
    Params(name): Params<String>,
    request: Request,
) -> laravel::Result<Json<Sent>> {
    let Message { text } = body(&request)?;
    if text.trim().is_empty() {
        return Err(laravel::abort_with(422, "Write a message first."));
    }
    let turn = hub.send(&name, &text).map_err(shown)?;
    Ok(Json(Sent { turn }))
}

pub async fn cancel(hub: Hub, Params(name): Params<String>) -> laravel::Result<NoContent> {
    hub.cancel(&name).map_err(shown)?;
    Ok(NoContent)
}

pub async fn restart(hub: Hub, Params(name): Params<String>) -> laravel::Result<NoContent> {
    hub.stop(&name).map_err(shown)?;
    hub.start(&name);
    Ok(NoContent)
}

pub async fn new_session(hub: Hub, Params(name): Params<String>) -> laravel::Result<NoContent> {
    hub.new_session(&name).map_err(shown)?;
    Ok(NoContent)
}

type Grant = Params<(String, String)>;

pub async fn link_skill(hub: Hub, Params((name, skill)): Grant) -> laravel::Result<NoContent> {
    hub.registry().link_skill(&name, &skill).map_err(shown)?;
    Ok(NoContent)
}

pub async fn unlink_skill(hub: Hub, Params((name, skill)): Grant) -> laravel::Result<NoContent> {
    hub.registry().unlink_skill(&name, &skill).map_err(shown)?;
    Ok(NoContent)
}

pub async fn allow_mcp(hub: Hub, Params((name, server)): Grant) -> laravel::Result<NoContent> {
    hub.registry().allow_mcp(&name, &server).map_err(shown)?;
    Ok(NoContent)
}

pub async fn deny_mcp(hub: Hub, Params((name, server)): Grant) -> laravel::Result<NoContent> {
    hub.registry().deny_mcp(&name, &server).map_err(shown)?;
    Ok(NoContent)
}
