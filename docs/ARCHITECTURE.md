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
    agent-core/     # pure Rust: agent model, registry, linker, runtimes, supervisor, SQLite store
    agentctl/       # CLI on top of agent-core (used by you and by the main agent)
    web/            # Laravel Rust: REST API, SSE updates, serves the UI (binary: agent-hub)
  frontend/         # React + Vite + shadcn/ui
  docs/
```

Rule: `agent-core` never depends on `web`. If the web framework changes, only `web/` changes.

## Data layout

Default root: `~/.agent-hub/` (change it with `--home` or `AGENT_HUB_HOME`).

```
shared/
  skills/<skill>/          # single copy of each skill
  mcp/<server>.yaml        # single definition of each MCP server
agents/
  <name>/
    agent.yaml             # definition (see below)
    AGENTS.md              # role instructions
    workspace/             # where the agent works, unless agent.yaml names another folder
    opencode/              # generated: config and skill links for the runtime
groups/
  <name>.yaml              # members
hub.db                     # SQLite: history (messages and tool calls) and sessions
```

### `agent.yaml`

```yaml
name: sam
role: Backend developer
color: sky                 # sky | coral | lilac | moss | rose | mint
runtime: opencode          # opencode | claude-code | codex (later)
provider: opencode-go
model: <model-id>
skills: [deploy-laravel]
mcp: [github, postgres]
workspace: /srv/projects/shop   # optional
```

### `shared/mcp/<server>.yaml`

```yaml
type: local                # or: type: remote, with url and headers
command: [npx, -y, some-mcp-server]
env:
  API_TOKEN: ${API_TOKEN}  # read from Agent Hub's environment when the agent runs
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
    fn configure(&self, home: &Home, agent: &Agent) -> Result<()>;
    fn send(&self, home: &Home, agent: &Agent, message: &str, session: Option<&str>)
        -> Result<EventStream>;   // session id, text, tool calls, then done or error
    fn info(&self, home: &Home) -> InfoFuture;   // logged-in providers and models
}
```
Implementations: `opencode` (first), `claude-code`, later `codex`. See [RUNTIMES.md](RUNTIMES.md).

### Supervisor
- One queue per agent: agents run in parallel, each agent handles its own messages in order.
- A lock file per agent keeps that order across processes, for example the hub and `agentctl`.
- Tracks status: `idle`, `busy`, `error` (last turn failed, still accepts messages), `stopped`. Status is kept in memory, so a restart clears it.
- Cancel ends the current turn; stop also drops queued messages and refuses new ones until started again.
- A turn runs to its end even if nobody is watching. Watchers subscribe to live updates, which carry the same entries that are saved to history.

### Store
- History is a list of entries grouped by turn: user message, agent text, tool calls, then done, error or stopped.
- Saves the session id per agent and runtime, so conversations survive restarts.
- Messages still waiting when the program exits stay in history but are not run again.

## Web (`crates/web`)

A thin layer over `agent-core`; it holds no agent logic.

| Route | Purpose |
|---|---|
| `GET, POST /api/agents`, `GET, PUT, DELETE /api/agents/{name}` | Manage agents |
| `GET /api/agents/{name}/history`, `POST .../messages` | Read a chat, send a message |
| `POST /api/agents/{name}/cancel`, `.../restart`, `.../new-session` | Control an agent |
| `PUT, DELETE /api/agents/{name}/skills/{skill}`, `.../mcp/{server}` | Grant or remove access |
| `GET /api/library`, `/api/library/skills/{skill}` | Shared skills and MCP servers |
| `GET /api/activity`, `/api/runtimes`, `/api/system` | Activity feed and settings |
| `GET /api/updates` | SSE: entries, status changes and turn endings for all agents |

- The UI loads data once, then applies updates from the one SSE stream. It reloads everything after a reconnect.
- Turns and edits made by `agentctl` run in another process, so they show up on the next reload, not live.
- `frontend/dist` is embedded in the binary at build time.

## Groups

A user message to a group is appended to the group transcript and queued for the @mentioned members, or for every member if nobody is mentioned. Each recipient gets the recent group context with the message. Replies are posted back to the group transcript and never trigger other agents, even if they contain an @mention.

## Main agent

A normal agent whose only allowed tool is `agentctl`. It can list, create and edit agents, link skills and MCP servers, and message agents or groups on your behalf. It does not get general shell access.

Deletes and access grants (skills, MCP servers) requested by the main agent need user confirmation. The hub enforces this, not the agent's instructions.

## `agentctl` (initial commands)

```
agentctl agent create <name> --role ... --model ... [--runtime --provider --workspace --skills --mcp]
agentctl agent list
agentctl agent show <name>
agentctl agent delete <name>
agentctl skill link <agent> <skill>      / unlink
agentctl mcp allow <agent> <server>      / deny
agentctl chat <agent> "<message>" [--new]
agentctl history <agent> [--limit <n>]
agentctl group create <name> --members a,b     # phase 4
agentctl group send <name> "<message>"         # phase 4
```

## Security notes

- There is no auth yet, so the hub refuses to start on anything but a loopback address. Phase 5 adds auth.
- Requests must name `localhost` or a loopback address as the host, and a browser's `Origin` must match it. This stops other websites from driving your agents.
- Agent replies can't load remote images in the UI; they are shown as links, so a reply can't leak data through an image address.
- Each agent works inside its own workspace, and its runtime config only contains the skills and MCP servers it was given. This is not a sandbox: file tools are kept inside the workspace, but an agent with a shell can still read and write anything the user running Agent Hub can.
- Provider credentials stay in each runtime's own credential store; Agent Hub does not store API keys in agent files.
