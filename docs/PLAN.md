# Plan

## Goal

A personal, self-hosted, browser-first hub on Linux for creating named agents. Each agent has its own role, runtime, provider and model. Skills and MCP servers live in one shared place, and each agent only gets the ones it is allowed. You can chat with any agent one-to-one, chat with groups, and use a main agent to manage the rest.

## Principles

- **Simple over complete.** Only what is needed for one person running a handful of agents.
- **Clean separation.** Agent logic has no dependency on the web framework.
- **Files first.** Agent and group definitions are plain files you can read, edit and version with git.
- **One copy of everything shared.** Skills and MCP servers are defined once and granted per agent.

## Scope

### In scope (v1)

- Create, edit, delete agents (name, role, instructions, runtime, provider, model, skills, MCP servers)
- Parallel agents: each agent works independently
- One-to-one chat per agent, with persistent sessions and history
- Groups and group chat
- Main (manager) agent that can manage agents through `agentctl`
- Browser UI
- Linux, local machine or VPS

### Out of scope (for now)

- Multiple users and teams
- Windows and macOS packaging
- Telegram and other chat channels (later, as an adapter)
- Visual workflow builders, scheduling, cost dashboards

## Build phases

| Phase | Deliverable | Done when |
|---|---|---|
| 0. Setup | Cargo workspace, CI build, docs | `cargo build` passes in CI |
| 1. Core + CLI | Registry, linker, `opencode` runtime, `agentctl create / list / chat` | You can create an agent on OpenCode Go and chat with it from the terminal; skills show up through symlinks |
| 2. Supervisor | Parallel agents, saved sessions, SQLite history | Two agents answer at the same time and keep context after a restart |
| 3. Web + UI | Laravel Rust API with SSE, React + shadcn UI | Everything from phase 1 works in the browser |
| 4. Groups + main agent | Group chat, manager agent using `agentctl` | Asking the main agent to "create a QA agent with pdf-tools" works |
| 5. More runtimes + VPS | `claude-code` runtime, auth, systemd unit, VPS deploy | Runs on a VPS behind auth; Claude Pro agents work |

## Next step

Agree on the UI (screens, layout, flows) before building. See open questions below.

## Open questions

- UI: screens, layout and main flows
- Where agent workspaces live by default (inside `~/.agent-hub` or a configurable projects folder)
- How much group context each member sees (last N messages vs. summary)
- Auth method for VPS use (basic auth, token, or Tailscale only)
