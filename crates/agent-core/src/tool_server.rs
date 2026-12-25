//! Offers the main agent's tools to its runtime over MCP.
//!
//! The runtime starts this program again with [`COMMAND`], which only passes lines
//! between the runtime and a socket. The tools themselves run in the supervisor's
//! process, where the runtime can't get around the confirmations.

use std::io;
use std::net::Shutdown;
use std::os::unix::net::UnixStream as BlockingUnixStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::Mutex;
use tokio::task::JoinSet;

use crate::manager::Tools;
use crate::{Error, Result};

/// Argument that makes `agentctl` and `agent-hub` call [`relay`].
pub const COMMAND: &str = "hub-tools";
/// Tells [`relay`] where the socket is.
pub const SOCKET_VARIABLE: &str = "AGENT_HUB_SOCKET";

/// The program to start for [`relay`].
pub(crate) fn program() -> Result<PathBuf> {
    let program = std::env::current_exe().map_err(Error::io(Path::new("current program")))?;
    Ok(installed(program))
}

/// Linux adds this to the path of a program that was replaced by an update while running.
fn installed(program: PathBuf) -> PathBuf {
    let replaced = program
        .to_str()
        .and_then(|path| path.strip_suffix(" (deleted)"))
        .map(PathBuf::from);
    match replaced {
        Some(path) if !program.exists() => path,
        _ => program,
    }
}

/// Lives as long as one turn. Its folder is only accessible to the current user.
pub(crate) struct ToolServer {
    listener: UnixListener,
    socket: PathBuf,
    _dir: TempDir,
}

impl ToolServer {
    pub fn open() -> Result<Self> {
        let dir = tempfile::tempdir().map_err(Error::io(&std::env::temp_dir()))?;
        let socket = dir.path().join("hub.sock");
        Ok(Self {
            listener: UnixListener::bind(&socket).map_err(Error::io(&socket))?,
            socket,
            _dir: dir,
        })
    }

    pub fn socket(&self) -> &Path {
        &self.socket
    }

    /// Runs until dropped, which also stops tool calls that are still running.
    pub async fn serve(&self, tools: Tools) -> Result<()> {
        let tools = Arc::new(tools);
        let mut connections = JoinSet::new();
        loop {
            let (stream, _) = self
                .listener
                .accept()
                .await
                .map_err(Error::io(&self.socket))?;
            connections.spawn(answer_requests(stream, tools.clone()));
        }
    }
}

#[derive(Deserialize)]
struct Request {
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

async fn answer_requests(stream: UnixStream, tools: Arc<Tools>) {
    let (input, output) = stream.into_split();
    let output = Arc::new(Mutex::new(output));
    let mut lines = BufReader::new(input).lines();
    let mut calls = JoinSet::new();
    while let Ok(Some(line)) = lines.next_line().await {
        let Ok(request) = serde_json::from_str::<Request>(&line) else {
            continue;
        };
        let Some(id) = request.id else {
            continue;
        };
        let (tools, output) = (tools.clone(), output.clone());
        calls.spawn(async move {
            let mut response = respond(&tools, &request.method, request.params).await;
            response["jsonrpc"] = "2.0".into();
            response["id"] = id;
            let line = format!("{response}\n");
            let _ = output.lock().await.write_all(line.as_bytes()).await;
        });
    }
}

async fn respond(tools: &Tools, method: &str, params: Value) -> Value {
    match method {
        "initialize" => json!({ "result": {
            "protocolVersion": params["protocolVersion"],
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "agent-hub", "version": env!("CARGO_PKG_VERSION") },
        }}),
        "ping" => json!({ "result": {} }),
        "tools/list" => json!({ "result": { "tools": Tools::definitions() } }),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or_default();
            let result = tools.call(name, params["arguments"].clone()).await;
            let failed = result.is_err();
            let text = result.unwrap_or_else(|error| error.to_string());
            json!({ "result": {
                "content": [{ "type": "text", "text": text }],
                "isError": failed,
            }})
        }
        _ => json!({ "error": { "code": -32601, "message": format!("unknown method {method}") } }),
    }
}

/// Connects stdin and stdout to the supervisor that started this runtime.
pub fn relay() -> io::Result<()> {
    let socket = std::env::var_os(SOCKET_VARIABLE).ok_or_else(|| {
        io::Error::other(format!(
            "{COMMAND} is only for the main agent's runtime ({SOCKET_VARIABLE} is not set)"
        ))
    })?;
    let mut stream = BlockingUnixStream::connect(socket)?;
    let mut requests = stream.try_clone()?;
    std::thread::spawn(move || {
        let _ = io::copy(&mut io::stdin(), &mut requests);
        let _ = requests.shutdown(Shutdown::Both);
    });
    io::copy(&mut stream, &mut io::stdout())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_updated_program_is_found_at_its_old_place() {
        assert_eq!(
            installed("/opt/agent-hub (deleted)".into()),
            PathBuf::from("/opt/agent-hub")
        );
        assert_eq!(
            installed("/opt/agent-hub".into()),
            PathBuf::from("/opt/agent-hub")
        );
    }
}
