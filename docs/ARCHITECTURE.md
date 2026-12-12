# Architecture

## Stack

| Layer | Choice |
|---|---|
| Backend | Rust, Cargo workspace |
| Web layer | Laravel Rust (beta), built on Axum and Tokio |
| Frontend | React, Vite, shadcn/ui |
| Live updates | Server-Sent Events (SSE) |
| Storage | Files for definitions, SQLite for messages and sessions |
| Deploy | One binary (frontend embedded) + a systemd unit |
| Platform | Linux first |

## Repository layout

```
agent-hub/
  crates/
    agent-core/     # pure Rust: agent model, registry, linker, runtimes, supervisor
    agentctl/       # CLI on top of agent-core (used by you and by the main agent)
    web/            # Laravel Rust: auth, REST API, SSE streams, SQLite
  frontend/         # React + Vite + shadcn/ui
  docs/
```

Rule: `agent-core` never depends on `web`. If the web framework changes, only `web/` changes.

## Data layout

Default root: `~/.agent-hub/` (configurable).

```
shared/
  skills/<skill>/          # single copy of each skill
  mcp/<server>.yaml        # single definition of each MCP server
agents/
  <name>/
    agent.yaml             # definition (see below)
    AGENTS.md              # role instructions
    workspace/             # where the agent works
groups/
  <name>.yaml              # members
hub.db                     # SQLite: messages, sessions, status, activity
```

### `agent.yaml`

```yaml
name: sam
role: Backend developer
runtime: opencode          # opencode | claude-code | codex (later)
provider: opencode-go
model: <model-id>
skills: [deploy-laravel]
mcp: [github, postgres]
```

### `groups/<name>.yaml`

```yaml
name: backend-team
members: [sam, ria]
```

## Core components (`agent-core`)

### Registry
Loads, creates, updates and deletes agents and groups. Validates `agent.yaml` (unknown skills, MCP servers or runtimes are errors).

### Linker
- **Skills:** creates symlinks from `shared/skills/<skill>` into the folder the agent's runtime reads skills from. Removing access means removing the link.
- **MCP:** generates the MCP config in the runtime's own format (for example `opencode.json` or `.mcp.json`) from `shared/mcp/*.yaml`, including only the agent's allowed servers. MCP servers are still defined once; only the generated file is per agent.

### Runtime trait
```rust
trait Runtime {
    async fn send(&self, agent: &Agent, message: &str, session: Option<SessionId>)
        -> Result<EventStream>;   // text deltas, tool calls, done, error
}
```
Implementations: `opencode` (first), `claude-code`, later `codex`. See [RUNTIMES.md](RUNTIMES.md).

### Supervisor
- One Tokio task and message queue per agent: agents run in parallel, each agent handles its own messages in order.
- Tracks status: `idle`, `busy`, `error`, `stopped`.
- Supports stop, restart, and cancelling the current turn.
- Saves the session id per agent so conversations survive restarts.

## Groups

A user message to a group is appended to the group transcript and queued for the @mentioned members, or for every member if nobody is mentioned. Each recipient gets the recent group context with the message. Replies are posted back to the group transcript and never trigger other agents, even if they contain an @mention.

## Main agent

A normal agent whose only allowed tool is `agentctl`. It can list, create and edit agents, link skills and MCP servers, and message agents or groups on your behalf. It does not get general shell access.

Deletes and access grants (skills, MCP servers) requested by the main agent need user confirmation. The hub enforces this, not the agent's instructions.

## `agentctl` (initial commands)

```
agentctl agent create <name> --role ... --runtime ... --provider ... --model ...
agentctl agent list
agentctl agent show <name>
agentctl agent delete <name>
agentctl skill link <agent> <skill>      / unlink
agentctl mcp allow <agent> <server>      / deny
agentctl chat <agent> "<message>"
agentctl group create <name> --members a,b
agentctl group send <name> "<message>"
```

## Security notes

- The UI must not be exposed on a VPS without auth.
- Each agent works inside its own workspace; runtime permissions are restricted per agent.
- Provider credentials stay in each runtime's own credential store; Agent Hub does not store API keys in agent files.
