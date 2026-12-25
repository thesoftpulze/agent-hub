# Architecture

## Stack

| Layer | Choice |
|---|---|
| Backend | Rust, Cargo workspace |
| Web layer | Laravel Rust (beta), built on Axum and Tokio |
| Frontend | React, Vite, shadcn/ui |
| Live updates | Server-Sent Events (SSE) |
| Storage | Files for definitions, SQLite for messages and sessions |
| Deploy | Docker image on GHCR, behind your own HTTPS proxy (see [the server guide](../site/guide/server.md)) |
| Platform | Linux first |

## Repository layout

```
agent-hub/
  crates/
    agent-core/     # pure Rust: agent model, registry, linker, runtimes, supervisor, SQLite store
    agentctl/       # CLI on top of agent-core (used by you and by the main agent)
    web/            # Laravel Rust: REST API, SSE updates, serves the UI (binary: agent-hub)
  frontend/         # React + Vite + shadcn/ui
  site/             # landing page and user docs (VitePress, GitHub Pages)
  docs/             # notes for developing Agent Hub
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
    opencode/ or claude/   # generated: config and skill links for the runtime
sign-in/                   # password hash and browser sessions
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

## Core components (`agent-core`)

### Registry
Loads, creates, updates and deletes agents. Validates `agent.yaml` (unknown skills, MCP servers or runtimes are errors).

### Linker
- **Skills:** creates symlinks from `shared/skills/<skill>` into the folder the agent's runtime reads skills from. Removing access means removing the link.
- **MCP:** generates the MCP config in the runtime's own format (for example `opencode.json` or `claude/mcp.json`) from `shared/mcp/*.yaml`, including only the agent's allowed servers. MCP servers are still defined once; only the generated file is per agent.

### Runtime trait
```rust
trait Runtime {
    fn configure(&self, home: &Home, agent: &Agent) -> Result<()>;
    fn send(&self, home: &Home, agent: &Agent, message: &str, session: Option<&str>,
            tools: Option<&Path>)   // socket with the main agent's tools
        -> Result<EventStream>;   // session id, pieces of text, text, tool calls, then done or error
    fn info(&self, home: &Home) -> InfoFuture;   // logged-in providers and models
}
```
Implementations: `opencode`, `claude-code`, later `codex`. Both start one CLI process per turn (`runtime/process.rs`) and use the same tool names in history. Closing the stream cancels the turn; it ends once the process has stopped, and only then does the agent take its next message. See [RUNTIMES.md](RUNTIMES.md).

### Supervisor
- One queue per agent: agents run in parallel, each agent handles its own messages in order.
- A lock file per agent keeps that order across processes, for example the hub and `agentctl`. Each unfinished turn also has a locked file in `agents/<name>/turns/`, so a waiting message is not mistaken for one whose process was killed.
- Tracks status: `idle`, `busy`, `elsewhere`, `error` (last turn failed, still accepts messages), `stopped`. Status is kept in memory, so a restart clears it. `elsewhere` means another process holds the agent's lock.
- Cancel ends the current turn; stop also drops queued messages and refuses new ones until started again. A turn that another process runs can only be cancelled there.
- A turn runs to its end even if nobody is watching. Watchers subscribe to live updates, which carry the same entries that are saved to history, plus pieces of a reply while it is written. Those pieces are never saved: the finished reply replaces them.

### Store
- History is a list of entries grouped by turn: user message, agent text, tool calls, the main agent's questions and changes, then done, error or stopped.
- Saves the session id per agent and runtime, so conversations survive restarts.
- Messages still waiting when the program exits stay in history but are not run again.

## Web (`crates/web`)

A thin layer over `agent-core`; it holds no agent logic.

| Route | Purpose |
|---|---|
| `GET, POST, DELETE /api/session` | Sign-in status, sign in, sign out; the only routes open without a session |
| `GET, POST /api/agents`, `GET, PUT, DELETE /api/agents/{name}` | Manage agents |
| `GET /api/broken-agents` | Agents whose files can't be read, and why |
| `GET /api/agents/{name}/history`, `POST .../messages` | Read a chat, send a message |
| `POST /api/agents/{name}/cancel`, `.../restart`, `.../new-session` | Control an agent |
| `PUT, DELETE /api/agents/{name}/skills/{skill}`, `.../mcp/{server}` | Grant or remove access |
| `POST /api/questions/{id}` | Answer a question from the main agent |
| `GET /api/library`, `/api/library/skills/{skill}` | Shared skills and MCP servers |
| `GET /api/activity`, `/api/runtimes`, `/api/system` | Activity feed and settings |
| `GET /api/updates` | SSE: entries, status changes and turn endings for all agents |

- The UI loads data once, then applies updates from the one SSE stream. It reloads everything after a reconnect.
- Turns and edits made by `agentctl` run in another process. Once a browser is connected, the hub checks every second for history entries it didn't write, changed agent files and agent locks held elsewhere, and sends them as live updates too.
- `frontend/dist` is embedded in the binary at build time.

## Main agent

The agent named `main` manages the others. It runs like any agent, but its only tools are the hub's own: no shell, files, web, skills or MCP servers.

```
runtime ── MCP ── agentctl/agent-hub hub-tools ── private socket ── supervisor (manager.rs)
```

- The generated runtime config allows no tool except the hub's. `hub-tools` only passes lines along; the tools run in the supervisor's process.
- The socket exists for one turn, in a folder only the current user can open.
- Tools: list and show agents, list the library and models, create, edit and delete agents, grant and remove access, message an agent, read a chat.
- These wait for the user: deleting an agent, granting skills or MCP servers, choosing a workspace folder, and replacing instructions. The supervisor does the asking, so neither the model nor its instructions can skip it. Stopping the turn withdraws the question.
- It can't change, message or delete itself.

Questions, answers and changes are saved in its history. `agentctl chat main` asks in the terminal.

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
```

## Security notes

- **Sign-in** is one password, set with `agent-hub password`. Only its bcrypt hash is stored. A session lasts 30 days in an `HttpOnly`, `SameSite=Strict` cookie; only a hash of it is stored. Changing the password ends every session, including open live updates at the next update.
- Each address gets 5 sign-in attempts per minute.
- On this machine the password is optional. With `AGENT_HUB_DOMAIN` set it is required, and the API stays closed until there is one. The hub refuses to listen on a public address without a domain.
- The hub itself has no TLS, so a public one must sit behind a proxy with HTTPS. It believes `X-Forwarded-For` only from this machine and private networks.
- Requests must name `localhost`, a loopback address or `AGENT_HUB_DOMAIN` as the host, and a browser's `Origin` must match it. This stops other websites from driving your agents.
- Agent replies can't load remote images in the UI; they are shown as links, so a reply can't leak data through an image address.
- Each agent works inside its own workspace, and its runtime config only contains the skills and MCP servers it was given. This is not a sandbox: file tools are kept inside the workspace, but an agent with a shell can still read and write anything the user running Agent Hub can.
- The main agent's confirmations cover what it does itself. It can also message agents that have a shell, and those can run `agentctl` or call the API like any program of yours. Give a shell-capable agent only work you would trust it with.
- In Docker the hub runs as a normal user without extra privileges, so agents can reach the container's files and the network, but not the rest of the VPS. They can still read everything in the container, including runtime logins, `.env` values and the sign-in files.
- Only the user running Agent Hub can open the data folder, which holds chats and generated config with MCP keys.
- Provider credentials stay in each runtime's own credential store; Agent Hub does not store API keys in agent files.
