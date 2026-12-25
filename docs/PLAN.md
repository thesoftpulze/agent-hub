# Plan

## Goal

Agent Hub is a free, open-source product of The SoftPulze. Anyone can install it on their own machine or server and run a small team of named AI agents from the browser.

Each agent has its own role, runtime, provider and model. Skills and MCP servers live in one shared place, and each agent only gets the ones it is allowed. You can chat with any agent one-to-one and use a main agent to manage the rest.

Many tools like this already exist, and most are complex. Agent Hub aims to be easy to install, simple to use and easy to maintain, without giving up power.

## Principles

- **Easy for anyone.** A new user goes from nothing to a first chat by following one page.
- **Simple over complete.** Only what is needed for one person running a handful of agents.
- **Clean separation.** Agent logic has no dependency on the web framework.
- **Files first.** Agent definitions are plain files you can read, edit and version with git.
- **One copy of everything shared.** Skills and MCP servers are defined once and granted per agent.

## Scope

### In scope (v1)

- Create, edit, delete agents (name, role, instructions, runtime, provider, model, skills, MCP servers)
- Parallel agents: each agent works independently
- One-to-one chat per agent, with persistent sessions and history
- Main (manager) agent that can manage the other agents
- Browser UI
- Linux, local machine or VPS

### Out of scope (for now)

- Groups and group chat (postponed; the design is kept in [UI.md](UI.md) and [DECISIONS.md](DECISIONS.md) #10-11)
- Multiple users and teams
- Windows and macOS packaging
- Telegram and other chat channels (later, as an adapter; Telegram is planned below)
- Visual workflow builders, scheduling, cost dashboards

## First build

| Phase | Deliverable | Done when |
|---|---|---|
| 0. Setup | Cargo workspace, CI build, docs | `cargo build` passes in CI |
| 1. Core + CLI | Registry, linker, `opencode` runtime, `agentctl create / list / chat` | You can create an agent on OpenCode Go and chat with it from the terminal; skills show up through symlinks |
| 2. Supervisor | Parallel agents, saved sessions, SQLite history | Two agents answer at the same time and keep context after a restart |
| 3. Web + UI | Laravel Rust API with SSE, React + shadcn UI | Everything from phase 1 works in the browser |
| 4. Main agent | Manager agent with its own tools, confirmations | Asking the main agent to "create a QA agent with pdf-tools" works |
| 5. More runtimes + VPS | `claude-code` runtime, sign-in, Docker image, VPS deploy | Runs on a VPS behind auth; Claude Pro agents work |

## Current plan

Phases 0 to 4 of the first build are done. From phase 5, the `claude-code` runtime, sign-in and the Docker image are done, and release 0.1.1 is out.

The work continues in this order. It is tracked in The SoftPulze's task board, one task per phase.

| Phase | Deliverable | Done when |
|---|---|---|
| 0. Groundwork | Baseline of all checks, goal and decisions written down, docs up to date | Every check passes locally and the docs match the code |
| 1. The SoftPulze branding | README, licence, package metadata, image labels, website and app credit | Every place Agent Hub appears names The SoftPulze the same way |
| 2. Own VPS | Deploy with Docker behind HTTPS, real use, fixes, backup drill | Runs on a VPS with sign-in; opencode and Claude agents work from a phone (finishes phase 5 above) |
| 3. Easy install and update | First-run setup screen, Linux downloads, install script, `agent-hub update` | A new user reaches a first chat from one page, with or without Docker |
| 4. UI tests | Unit tests and one browser test against the built binary, in CI | CI runs both on every push |
| 5. Live typing | Replies appear word by word | Claude Code agents type live; the opencode path is decided |
| 6. Terminal changes live | Chats, edits and busy status from `agentctl` show without a reload | A chat started in the terminal shows live in the browser |
| 7. Telegram | Chat with agents and confirm the main agent's actions from Telegram | Only the configured user can use the bot |
| 8. Ready for contributors | Contributing guide, templates, code of conduct, security policy, starter issues | An outside contributor can find their way in |

Agent Hub stays in beta until Laravel Rust has a stable release ([DECISIONS.md](DECISIONS.md) #42).
