use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::{Map, Value, json};
use tokio::process::Command;

use super::process::{self, shorten};
use super::{Event, EventStream, HUB_SERVER, InfoFuture, Model, Runtime, RuntimeInfo};
use crate::mcp::McpServer;
use crate::store::ToolCall;
use crate::tool_server::{COMMAND, SOCKET_VARIABLE};
use crate::{Agent, Error, Home, Result, fs, linker};

pub struct OpenCode {
    program: PathBuf,
}

impl Default for OpenCode {
    fn default() -> Self {
        Self::new("opencode")
    }
}

impl OpenCode {
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
        }
    }
}

impl Runtime for OpenCode {
    fn configure(&self, home: &Home, agent: &Agent) -> Result<()> {
        let dir = config_dir(home, agent);
        linker::link_skills(home, &agent.skills, &dir.join("skills"))?;
        fs::ensure_symlink(Path::new("../AGENTS.md"), &dir.join("AGENTS.md"))?;
        let config = format!("{:#}\n", config(home, agent)?);
        fs::write_if_changed(&dir.join("opencode.json"), &config)
    }

    fn send(
        &self,
        home: &Home,
        agent: &Agent,
        message: &str,
        session: Option<&str>,
        tools: Option<&Path>,
    ) -> Result<EventStream> {
        let mut command = Command::new(&self.program);
        command
            .args(["run", "--standalone", "--format", "json", "--model"])
            .arg(format!("{}/{}", agent.provider, agent.model))
            // Replaces the user's global opencode config, which keeps their own skills
            // and MCP servers away from the agent.
            .env("OPENCODE_CONFIG_DIR", config_dir(home, agent))
            .env("NO_COLOR", "1")
            .current_dir(agent.workspace_dir(home));
        if let Some(session) = session {
            command.args(["--session", session]);
        }
        if let Some(socket) = tools {
            command.env(SOCKET_VARIABLE, socket);
        }
        let mut has_session = false;
        process::run(command, message, move |line| read(line, &mut has_session))
    }

    fn info(&self, home: &Home) -> InfoFuture {
        let program = self.program.clone();
        let dir = home.opencode_dir();
        Box::pin(async move {
            fs::create_dir_all(&dir)?;
            // One at a time: on a new machine both would set up opencode's database.
            let auth = ["auth", "list", "--standalone", "--format", "json"];
            let providers = list(&program, &dir, &auth).await?;
            let models = list(&program, &dir, &["models", "--standalone"]).await?;
            Ok(RuntimeInfo {
                providers: serde_json::from_str(&providers)
                    .map_err(|e| Error::Runtime(format!("unexpected opencode output: {e}")))?,
                models: models.lines().filter_map(parse_model).collect(),
            })
        })
    }
}

async fn list(program: &Path, config_dir: &Path, args: &[&str]) -> Result<String> {
    let mut command = Command::new(program);
    command
        .args(args)
        .env("OPENCODE_CONFIG_DIR", config_dir)
        .env("NO_COLOR", "1")
        .current_dir(config_dir);
    let output = process::output(command).await?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        let message = String::from_utf8_lossy(&output.stderr);
        Err(Error::Runtime(format!(
            "opencode {} failed: {}",
            args.join(" "),
            message.trim()
        )))
    }
}

fn parse_model(line: &str) -> Option<Model> {
    let (provider, name) = line.trim().split_once('/')?;
    Some(Model {
        provider: provider.to_owned(),
        name: name.to_owned(),
    })
}

fn config_dir(home: &Home, agent: &Agent) -> PathBuf {
    home.agent_dir(&agent.name).join("opencode")
}

fn config(home: &Home, agent: &Agent) -> Result<Value> {
    if agent.is_main() {
        return main_config();
    }
    let skill_links = config_dir(home, agent).join("skills");
    let rule = |action: &str, resource: &str, effect: &str| json!({ "action": action, "resource": resource, "effect": effect });

    let mut permissions = vec![
        rule("skill", "*", "deny"),
        rule("external_directory", "*", "deny"),
    ];
    for skill in &agent.skills {
        permissions.push(rule("skill", skill, "allow"));
        for dir in [skill_links.join(skill), home.skill_dir(skill)] {
            let files = format!("{}/*", dir.display());
            permissions.push(rule("external_directory", &files, "allow"));
        }
    }

    let mut servers = Map::new();
    for name in &agent.mcp {
        servers.insert(name.clone(), mcp_config(McpServer::load(home, name)?));
    }

    Ok(json!({
        "$schema": "https://opencode.ai/config.json",
        "permissions": permissions,
        "mcp": { "servers": servers },
    }))
}

/// Only the hub's tools: no shell, files, web or subagents.
fn main_config() -> Result<Value> {
    let program = std::env::current_exe().map_err(Error::io(Path::new("current program")))?;
    let mut environment = Map::new();
    environment.insert(
        SOCKET_VARIABLE.into(),
        format!("{{env:{SOCKET_VARIABLE}}}").into(),
    );
    Ok(json!({
        "$schema": "https://opencode.ai/config.json",
        "permissions": [
            { "action": "*", "resource": "*", "effect": "deny" },
            { "action": format!("{HUB_SERVER}_*"), "resource": "*", "effect": "allow" },
        ],
        "mcp": { "servers": { HUB_SERVER: {
            "type": "local",
            "command": [program, COMMAND],
            "environment": environment,
            "codemode": false,
            "protocol": "legacy",
        }}},
    }))
}

fn mcp_config(server: McpServer) -> Value {
    let convert = |(key, value): (String, String)| (key, env_syntax(&value).into());
    match server {
        McpServer::Local { command, env } => json!({
            "type": "local",
            "command": command.iter().map(|arg| env_syntax(arg)).collect::<Vec<_>>(),
            "environment": env.into_iter().map(convert).collect::<Map<_, _>>(),
        }),
        McpServer::Remote { url, headers } => json!({
            "type": "remote",
            "url": env_syntax(&url),
            "headers": headers.into_iter().map(convert).collect::<Map<_, _>>(),
        }),
    }
}

/// Rewrites `${NAME}` to opencode's `{env:NAME}`.
fn env_syntax(value: &str) -> String {
    let mut result = String::new();
    let mut rest = value;
    while let Some((before, after)) = rest.split_once("${") {
        let Some((name, tail)) = after.split_once('}') else {
            break;
        };
        result.push_str(before);
        result.push_str(&format!("{{env:{name}}}"));
        rest = tail;
    }
    result + rest
}

#[derive(Deserialize)]
struct Line {
    #[serde(rename = "type")]
    kind: String,
    #[serde(rename = "sessionID")]
    session: Option<String>,
    #[serde(default)]
    part: Value,
    #[serde(default)]
    error: Value,
}

fn read(line: &str, has_session: &mut bool) -> Vec<Event> {
    let Ok(line) = serde_json::from_str::<Line>(line) else {
        return Vec::new();
    };
    let session = line.session.clone().filter(|_| !*has_session);
    *has_session |= session.is_some();
    session
        .map(Event::Session)
        .into_iter()
        .chain(parse(&line))
        .collect()
}

fn parse(line: &Line) -> Option<Event> {
    match line.kind.as_str() {
        "text" => Some(Event::Text(line.part["text"].as_str()?.to_owned())),
        "tool_use" => {
            let state = &line.part["state"];
            Some(Event::ToolCall(ToolCall {
                name: line.part["tool"].as_str()?.to_owned(),
                input: state["input"].clone(),
                output: state["output"].as_str().map(shorten),
                diff: diff(state),
                error: (state["status"] == "error").then(|| describe(&state["error"])),
            }))
        }
        "error" => Some(Event::Error(match line.error["type"].as_str() {
            Some("provider.rate-limit") => format!(
                "{} (rate limit reached: try again later or use another model)",
                describe(&line.error)
            ),
            _ => describe(&line.error),
        })),
        _ => None,
    }
}

fn diff(state: &Value) -> Option<String> {
    let files = state["metadata"]["metadata"]["files"].as_array()?;
    let patches: Vec<_> = files
        .iter()
        .filter_map(|file| file["patch"].as_str())
        .collect();
    (!patches.is_empty()).then(|| patches.join("\n"))
}

fn describe(error: &Value) -> String {
    error["message"]
        .as_str()
        .or(error.as_str())
        .map_or_else(|| error.to_string(), str::to_owned)
}
