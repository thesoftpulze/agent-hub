use std::path::PathBuf;

use agent_core::{Color, RuntimeKind};
use clap::{Args, Parser, Subcommand};

/// Manage and chat with Agent Hub agents.
#[derive(Parser)]
#[command(version = concat!(env!("CARGO_PKG_VERSION"), " by The SoftPulze"))]
pub struct Cli {
    /// Data folder [default: ~/.agent-hub]
    #[arg(long, global = true, env = "AGENT_HUB_HOME")]
    pub home: Option<PathBuf>,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Create, list, show and delete agents
    #[command(subcommand)]
    Agent(AgentCommand),
    /// Give agents access to shared skills
    #[command(subcommand)]
    Skill(SkillCommand),
    /// Give agents access to shared MCP servers
    #[command(subcommand)]
    Mcp(McpCommand),
    /// Send a message to an agent and print its reply
    Chat {
        agent: String,
        message: String,
        /// Start a new session without the earlier context
        #[arg(long)]
        new: bool,
    },
    /// Show an agent's latest messages
    History {
        agent: String,
        /// Number of entries to show, tool calls included
        #[arg(long, default_value_t = 50)]
        limit: u32,
    },
    /// Started by the main agent's runtime
    #[command(name = agent_core::tool_server::COMMAND, hide = true)]
    HubTools,
}

#[derive(Subcommand)]
pub enum AgentCommand {
    Create(CreateAgent),
    List,
    Show {
        name: String,
    },
    /// Delete an agent, its instructions, default workspace and chat history
    Delete {
        name: String,
        /// Do not ask for confirmation
        #[arg(long)]
        yes: bool,
    },
}

#[derive(Args)]
pub struct CreateAgent {
    pub name: String,
    #[arg(long)]
    pub role: String,
    /// sky, coral, lilac, moss, rose or mint
    #[arg(long, default_value_t)]
    pub color: Color,
    /// opencode or claude-code
    #[arg(long, default_value_t = RuntimeKind::OpenCode)]
    pub runtime: RuntimeKind,
    /// [default: opencode-go, or claude for claude-code]
    #[arg(long)]
    pub provider: Option<String>,
    #[arg(long)]
    pub model: String,
    /// Existing folder to work in [default: a new folder of the agent's own]
    #[arg(long)]
    pub workspace: Option<PathBuf>,
    /// Comma-separated shared skills
    #[arg(long, value_delimiter = ',')]
    pub skills: Vec<String>,
    /// Comma-separated shared MCP servers
    #[arg(long, value_delimiter = ',')]
    pub mcp: Vec<String>,
}

#[derive(Subcommand)]
pub enum SkillCommand {
    Link { agent: String, skill: String },
    Unlink { agent: String, skill: String },
}

#[derive(Subcommand)]
pub enum McpCommand {
    Allow { agent: String, server: String },
    Deny { agent: String, server: String },
}
