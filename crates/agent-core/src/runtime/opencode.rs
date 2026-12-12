use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde::Deserialize;
use serde_json::{Map, Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::mpsc;

use super::{Event, EventStream, InfoFuture, Model, Runtime, RuntimeInfo};
use crate::mcp::McpServer;
use crate::store::ToolCall;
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
    ) -> Result<EventStream> {
        let mut command = Command::new(&self.program);
        command
            .args(["run", "--standalone", "--format", "json", "--model"])
            .arg(format!("{}/{}", agent.provider, agent.model))
            // Replaces the user's global opencode config, which keeps their own skills
            // and MCP servers away from the agent.
            .env("OPENCODE_CONFIG_DIR", config_dir(home, agent))
            .env("NO_COLOR", "1")
            .current_dir(agent.workspace_dir(home))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        if let Some(session) = session {
            command.args(["--session", session]);
        }
        let child = command.spawn().map_err(start_error(&self.program))?;

        let (events, stream) = mpsc::channel(64);
        let message = message.to_owned();
        tokio::spawn(async move {
            tokio::select! {
                () = events.closed() => {}
                last = run_turn(child, message, &events) => {
                    let _ = events.send(last).await;
                }
            }
        });
        Ok(stream)
    }

    fn info(&self, home: &Home) -> InfoFuture {
        let program = self.program.clone();
        let dir = home.opencode_dir();
        Box::pin(async move {
            fs::create_dir_all(&dir)?;
            let (providers, models) = tokio::try_join!(
                list(&program, &dir, &["auth", "list", "--format", "json"]),
                list(&program, &dir, &["models", "--standalone"]),
            )?;
            Ok(RuntimeInfo {
                providers: serde_json::from_str(&providers)
                    .map_err(|e| Error::Runtime(format!("unexpected opencode output: {e}")))?,
                models: models.lines().filter_map(parse_model).collect(),
            })
        })
    }
}

async fn list(program: &Path, config_dir: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new(program)
        .args(args)
        .env("OPENCODE_CONFIG_DIR", config_dir)
        .env("NO_COLOR", "1")
        .current_dir(config_dir)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output()
        .await
        .map_err(start_error(program))?;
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

fn start_error(program: &Path) -> impl FnOnce(std::io::Error) -> Error {
    let program = program.display().to_string();
    move |source| Error::RuntimeStart { program, source }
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

async fn run_turn(mut child: Child, message: String, events: &mpsc::Sender<Event>) -> Event {
    let (Some(mut stdin), Some(stdout), Some(mut stderr)) =
        (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        unreachable!("all three streams are piped");
    };

    let input = async move {
        // Fails only if opencode exits early, which is reported through its exit status.
        let _ = stdin.write_all(message.as_bytes()).await;
    };
    let diagnostics = async {
        let mut bytes = Vec::new();
        let _ = stderr.read_to_end(&mut bytes).await;
        String::from_utf8_lossy(&bytes).trim().to_owned()
    };
    let output = async {
        let mut lines = BufReader::new(stdout).lines();
        let mut session_sent = false;
        let mut failure = None;
        while let Ok(Some(line)) = lines.next_line().await {
            let Ok(line) = serde_json::from_str::<Line>(&line) else {
                continue;
            };
            if let Some(session) = &line.session
                && !session_sent
            {
                session_sent = true;
                let _ = events.send(Event::Session(session.clone())).await;
            }
            match parse(&line) {
                Some(Event::Error(message)) => failure = Some(message),
                Some(event) => {
                    let _ = events.send(event).await;
                }
                None => {}
            }
        }
        failure
    };

    let ((), diagnostics, failure) = tokio::join!(input, diagnostics, output);
    match (child.wait().await, failure) {
        (_, Some(message)) => Event::Error(message),
        (Ok(status), None) if status.success() => Event::Done,
        (Ok(status), None) if diagnostics.is_empty() => {
            Event::Error(format!("opencode failed ({status})"))
        }
        (Ok(status), None) => Event::Error(format!("opencode failed ({status}): {diagnostics}")),
        (Err(error), None) => Event::Error(format!("opencode failed: {error}")),
    }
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
        "error" => Some(Event::Error(describe(&line.error))),
        _ => None,
    }
}

/// Keeps history small when a tool returns a whole file or log.
fn shorten(output: &str) -> String {
    const LIMIT: usize = 4000;
    match output.char_indices().nth(LIMIT) {
        Some((end, _)) => format!("{}\n… shortened", &output[..end]),
        None => output.to_owned(),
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
