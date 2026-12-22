use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::{Map, Value, json};
use tokio::process::Command;

use super::process::{self, shorten};
use super::{Event, EventStream, HUB_SERVER, InfoFuture, Model, Provider, Runtime, RuntimeInfo};
use crate::mcp::McpServer;
use crate::store::ToolCall;
use crate::tool_server::{COMMAND, SOCKET_VARIABLE};
use crate::{Agent, Error, Home, Result, fs, linker};

/// The account `claude` is signed in to, usually a Claude subscription.
const ACCOUNT: &str = "claude";
/// Pay-per-use through [`API_KEY`].
const API: &str = "anthropic-api";
const API_KEY: &str = "ANTHROPIC_API_KEY";

/// Always the latest version of each model. `claude` can't list them itself.
const MODELS: [&str; 4] = ["sonnet", "opus", "haiku", "fable"];

const TOOLS: &str = "Bash,Read,Edit,Write,WebFetch,WebSearch,Skill,Agent";

pub struct ClaudeCode {
    program: PathBuf,
}

impl Default for ClaudeCode {
    fn default() -> Self {
        Self::new("claude")
    }
}

impl ClaudeCode {
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
        }
    }
}

impl Runtime for ClaudeCode {
    fn configure(&self, home: &Home, agent: &Agent) -> Result<()> {
        let dir = config_dir(home, agent);
        linker::link_skills(home, &agent.skills, &dir.join(".claude/skills"))?;
        let mcp = format!("{:#}\n", mcp_config(home, agent)?);
        fs::write_if_changed(&dir.join("mcp.json"), &mcp)?;
        let settings = format!("{:#}\n", settings(home, agent));
        fs::write_if_changed(&dir.join("settings.json"), &settings)
    }

    fn send(
        &self,
        home: &Home,
        agent: &Agent,
        message: &str,
        session: Option<&str>,
        tools: Option<&Path>,
    ) -> Result<EventStream> {
        let dir = config_dir(home, agent);
        let mut command = Command::new(&self.program);
        command
            .args(["--print", "--verbose", "--output-format", "stream-json"])
            .arg("--include-partial-messages")
            .args(["--model", &agent.model])
            .arg("--append-system-prompt-file")
            .arg(home.instructions_file(&agent.name))
            // A resumed session would otherwise keep the instructions it started with.
            .args(["--system-prompt-snapshot", "off"])
            .arg("--settings")
            .arg(dir.join("settings.json"))
            .arg("--mcp-config")
            .arg(dir.join("mcp.json"))
            .arg("--strict-mcp-config")
            .args(["--permission-mode", "acceptEdits"])
            .args(["--permission-prompts", "none"])
            .env("CLAUDE_CODE_DISABLE_BACKGROUND_TASKS", "1")
            // The main agent's tools may wait hours for the user.
            .env("CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT", "0")
            .current_dir(agent.workspace_dir(home));
        // Leaving out the "user" source keeps the user's own settings, skills, hooks and
        // instructions away from the agent.
        if agent.is_main() {
            command.args(["--setting-sources", "", "--tools", ""]);
            command.arg("--disable-slash-commands");
        } else {
            command.args(["--setting-sources", "project", "--tools", TOOLS]);
            command.arg("--add-dir").arg(dir);
        }
        match agent.provider.as_str() {
            ACCOUNT => use_account(&mut command),
            API if has_api_key() => {}
            API => return Err(Error::Runtime(format!("{API_KEY} is not set"))),
            other => {
                return Err(Error::Runtime(format!(
                    "claude-code has no provider '{other}', expected {ACCOUNT} or {API}"
                )));
            }
        }
        if let Some(session) = session {
            command.args(["--resume", session]);
        }
        if let Some(socket) = tools {
            command.env(SOCKET_VARIABLE, socket);
        }
        let mut output = Output::default();
        process::run(command, message, move |line| output.read(line))
    }

    fn info(&self, _home: &Home) -> InfoFuture {
        let mut command = Command::new(&self.program);
        command.args(["auth", "status"]);
        use_account(&mut command);
        Box::pin(async move {
            let output = process::output(command).await?;
            let status: AuthStatus = serde_json::from_slice(&output.stdout)
                .map_err(|e| Error::Runtime(format!("unexpected claude output: {e}")))?;
            let mut providers = Vec::new();
            if status.logged_in {
                providers.push(Provider {
                    id: ACCOUNT.into(),
                    name: match status.subscription {
                        Some(plan) => format!("Claude subscription ({plan})"),
                        None => "Claude login".into(),
                    },
                });
            }
            if has_api_key() {
                providers.push(Provider {
                    id: API.into(),
                    name: "Anthropic API key".into(),
                });
            }
            let models = providers
                .iter()
                .flat_map(|provider| {
                    MODELS.map(|name| Model {
                        provider: provider.id.clone(),
                        name: name.into(),
                    })
                })
                .collect();
            Ok(RuntimeInfo { providers, models })
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuthStatus {
    logged_in: bool,
    #[serde(rename = "subscriptionType")]
    subscription: Option<String>,
}

fn has_api_key() -> bool {
    std::env::var_os(API_KEY).is_some_and(|key| !key.is_empty())
}

/// `claude` prefers these over the login, which would bill the API instead.
fn use_account(command: &mut Command) {
    command
        .env_remove(API_KEY)
        .env_remove("ANTHROPIC_AUTH_TOKEN");
}

fn config_dir(home: &Home, agent: &Agent) -> PathBuf {
    home.agent_dir(&agent.name).join("claude")
}

fn settings(home: &Home, agent: &Agent) -> Value {
    let mut allow = Vec::new();
    if agent.is_main() {
        allow.push(format!("mcp__{HUB_SERVER}__*"));
    } else {
        allow.extend(["Bash", "WebFetch", "WebSearch", "Agent"].map(str::to_owned));
    }
    for skill in &agent.skills {
        allow.push(format!("Skill({skill})"));
        // Read rules only match the real location, and skills are symlinks.
        let dir = home.skill_dir(skill);
        let dir = dir.canonicalize().unwrap_or(dir);
        allow.push(format!("Read(/{}/**)", dir.display()));
    }
    allow.extend(agent.mcp.iter().map(|server| format!("mcp__{server}__*")));

    // Claude also looks for instructions in the folders above the workspace.
    let mut excluded = vec![home.instructions_file(&agent.name)];
    excluded.extend(std::env::home_dir().map(|dir| dir.join(".claude/**")));

    json!({
        "permissions": { "allow": allow },
        "claudeMdExcludes": excluded,
        "autoMemoryEnabled": false,
        "disableBundledSkills": true,
    })
}

fn mcp_config(home: &Home, agent: &Agent) -> Result<Value> {
    let mut servers = Map::new();
    if agent.is_main() {
        let program = std::env::current_exe().map_err(Error::io(Path::new("current program")))?;
        let mut env = Map::new();
        env.insert(
            SOCKET_VARIABLE.into(),
            format!("${{{SOCKET_VARIABLE}}}").into(),
        );
        let server = json!({ "type": "stdio", "command": program, "args": [COMMAND], "env": env });
        servers.insert(HUB_SERVER.into(), server);
    }
    for name in &agent.mcp {
        let server = match McpServer::load(home, name)? {
            McpServer::Local { command, env } => json!({
                "type": "stdio",
                "command": command.first(),
                "args": command.get(1..),
                "env": env,
            }),
            McpServer::Remote { url, headers } => {
                json!({ "type": "http", "url": url, "headers": headers })
            }
        };
        servers.insert(name.clone(), server);
    }
    Ok(json!({ "mcpServers": servers }))
}

/// Turns the lines `claude` prints during one turn into events.
#[derive(Default)]
struct Output {
    workspace: String,
    has_session: bool,
    has_text: bool,
    /// Tool calls without a result yet, by id.
    calls: HashMap<String, ToolCall>,
}

impl Output {
    fn read(&mut self, line: &str) -> Vec<Event> {
        let Ok(line) = serde_json::from_str::<Value>(line) else {
            return Vec::new();
        };
        let from_subagent = line["parent_tool_use_id"].is_string();
        match line["type"].as_str() {
            Some("system") if line["subtype"] == "init" => {
                self.workspace = format!("{}/", line["cwd"].as_str().unwrap_or_default());
                Vec::new()
            }
            Some("stream_event") if !from_subagent => read_delta(&line["event"]),
            Some("assistant") if !from_subagent => self.read_reply(&line),
            Some("user") if !from_subagent => self.read_tool_results(&line),
            Some("result") => self.read_end(&line),
            _ => Vec::new(),
        }
    }

    fn read_reply(&mut self, line: &Value) -> Vec<Event> {
        let message = &line["message"];
        // Written by claude itself, such as errors that the last line repeats.
        if message["model"] == "<synthetic>" {
            return Vec::new();
        }
        let mut events = Vec::new();
        // Before the first reply there is nothing to resume.
        if let Some(session) = line["session_id"].as_str()
            && !self.has_session
        {
            self.has_session = true;
            events.push(Event::Session(session.to_owned()));
        }
        for block in message["content"].as_array().into_iter().flatten() {
            match block["type"].as_str() {
                Some("text") => events.extend(self.read_text(&block["text"])),
                Some("tool_use") => {
                    let call = ToolCall {
                        name: tool_name(block["name"].as_str().unwrap_or_default()),
                        input: self.shorten_path(block["input"].clone()),
                        output: None,
                        diff: None,
                        error: None,
                    };
                    let id = block["id"].as_str().unwrap_or_default();
                    self.calls.insert(id.to_owned(), call);
                }
                _ => {}
            }
        }
        events
    }

    /// `claude` always uses absolute paths, which hide the file name in the UI.
    fn shorten_path(&self, mut input: Value) -> Value {
        if let Some(path) = input.get_mut("file_path")
            && let Some(inside) = path
                .as_str()
                .and_then(|path| path.strip_prefix(&self.workspace))
        {
            *path = inside.into();
        }
        input
    }

    fn read_text(&mut self, text: &Value) -> Option<Event> {
        let text = text.as_str().filter(|text| !text.trim().is_empty())?;
        self.has_text = true;
        Some(Event::Text(text.to_owned()))
    }

    fn read_tool_results(&mut self, line: &Value) -> Vec<Event> {
        let blocks = line["message"]["content"].as_array().into_iter().flatten();
        blocks
            .filter_map(|block| {
                let mut call = self.calls.remove(block["tool_use_id"].as_str()?)?;
                let content = plain_text(&block["content"]);
                if block["is_error"] == true {
                    call.error = Some(shorten(&content));
                } else {
                    call.output = Some(shorten(&content));
                    call.diff = diff(&line["tool_use_result"]);
                }
                Some(Event::ToolCall(call))
            })
            .collect()
    }

    fn read_end(&mut self, line: &Value) -> Vec<Event> {
        if line["is_error"] == true {
            return vec![Event::Error(describe_failure(line))];
        }
        if self.has_text {
            return Vec::new();
        }
        self.read_text(&line["result"]).into_iter().collect()
    }
}

/// A piece of reply text from `--include-partial-messages`; other stream events are skipped.
fn read_delta(event: &Value) -> Vec<Event> {
    let delta = &event["delta"];
    match delta["text"].as_str() {
        Some(text) if event["type"] == "content_block_delta" && delta["type"] == "text_delta" => {
            vec![Event::TextDelta(text.to_owned())]
        }
        _ => Vec::new(),
    }
}

fn describe_failure(line: &Value) -> String {
    let message = line["result"]
        .as_str()
        .or(line["errors"][0].as_str())
        .or(line["subtype"].as_str())
        .unwrap_or("claude failed");
    if message.starts_with("No conversation found") {
        "Claude no longer has this conversation. Start a new session.".to_owned()
    } else {
        message.to_owned()
    }
}

/// Names tools the way opencode does, so the rest of the hub sees one set of names.
fn tool_name(name: &str) -> String {
    match name {
        "Bash" => "shell".to_owned(),
        "Agent" | "Task" => "subagent".to_owned(),
        _ => match name.strip_prefix("mcp__") {
            Some(tool) => tool.replacen("__", "_", 1),
            None => name.to_lowercase(),
        },
    }
}

fn plain_text(content: &Value) -> String {
    if let Some(text) = content.as_str() {
        return text.to_owned();
    }
    let blocks = content.as_array().into_iter().flatten();
    blocks
        .filter_map(|block| block["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

fn diff(result: &Value) -> Option<String> {
    let hunks: Vec<_> = result["structuredPatch"]
        .as_array()?
        .iter()
        .filter_map(|hunk| {
            let lines = hunk["lines"].as_array()?.iter().filter_map(Value::as_str);
            Some(format!(
                "@@ -{},{} +{},{} @@\n{}",
                hunk["oldStart"],
                hunk["oldLines"],
                hunk["newStart"],
                hunk["newLines"],
                lines.collect::<Vec<_>>().join("\n")
            ))
        })
        .collect();
    (!hunks.is_empty()).then(|| hunks.join("\n"))
}
