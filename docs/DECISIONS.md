# Decision log

| # | Date | Decision | Why |
|---|---|---|---|
| 1 | 2026-12-13 | Build a small custom hub instead of adopting OpenClaw or AI Maestro | Both felt too complex and overloaded for the need |
| 2 | 2026-12-13 | Rust backend, Laravel Rust for the web layer only | Good fit for parallel long-running processes and single-binary deploys; beta risk is acceptable for personal use and contained to `web/` |
| 3 | 2026-12-13 | React + Vite + shadcn/ui frontend, embedded in the binary | Familiar, clean components, one-file deploys |
| 4 | 2026-12-13 | Definitions as files, history in SQLite | Easy to read, edit and version; simple storage |
| 5 | 2026-12-13 | Shared skills symlinked per agent; MCP defined once and generated per runtime | No duplication; runtimes use different MCP config formats |
| 6 | 2026-12-13 | Runtime adapter layer; `opencode` with OpenCode Go first | Covers most providers with one runtime |
| 7 | 2026-12-13 | Claude subscription only through the official `claude` CLI | Anthropic's terms forbid subscriptions in third-party tools |
| 8 | 2026-12-13 | Linux and browser first | Keeps v1 small |
| 9 | 2026-12-13 | Discuss UI before building | Avoid rework |
| 10 | 2026-12-13 | In groups, only @mentioned agents reply; no mention means everyone; agent replies never trigger agents | Predictable, no reply loops, saves rate limit |
| 11 | 2026-12-13 | Create/edit agent is a full page, not a side sheet | Room for the `AGENTS.md` editor and access lists; linkable; works on mobile |
| 12 | 2026-12-13 | Main agent needs confirmation for destructive actions and access grants | A grant can expose things like GitHub or a database; routine setup stays fast |
| 13 | 2026-12-13 | Chat works on mobile in v1; Library and access matrix are desktop-first | Useful from a phone without designing every screen twice |
| 14 | 2026-12-13 | v1 includes an activity log and inline diffs, no workspace file browser | Helps follow parallel agents; an editor or SSH covers browsing files |
| 15 | 2026-12-13 | Soft charcoal look with muted agent colours, one periwinkle accent, Geist; light theme too | Easy on the eyes and modern; the first green and brass version was too strong |
| 16 | 2026-12-13 | Workspaces live in `agents/<name>/workspace` by default; `workspace` in `agent.yaml` can point at an existing folder | Works out of the box, and agents can still work on real projects |
| 17 | 2026-12-13 | Each agent gets its own opencode config folder instead of sharing the user's global one | Agents only see the skills and MCP servers they were given |
| 18 | 2026-12-13 | History and sessions live in `agent-core` (SQLite through `rusqlite`), not in `web` | `agentctl` needs them too, and the web layer stays replaceable |
| 19 | 2026-12-13 | Deleting an agent also deletes its history | A new agent with the same name must not inherit old context |
| 20 | 2026-12-13 | The web layer uses Laravel Rust without its database, sessions or Inertia; a plain JSON API plus one SSE stream | The data lives in `agent-core`, so the framework only handles HTTP |
| 21 | 2026-12-13 | The hub only listens on loopback addresses until auth exists | Anyone who can reach it can run commands through an agent |
| 22 | 2026-12-13 | Every finished turn ends with a saved done, error or stopped entry | The UI can tell running, waiting and finished turns apart after a reload or crash |
| 23 | 2026-12-13 | Skills and MCP servers are added as files, not in the UI | Files first; MCP definitions run commands, so the browser should not create them before auth exists |
| 24 | 2026-12-13 | Groups are postponed | Not needed for now; one-to-one chat and the main agent cover daily use |
| 25 | 2026-12-13 | The main agent gets hub tools over MCP instead of `agentctl` in a shell | A shell limited to one command is easy to escape; with no shell the hub can enforce confirmations |
| 26 | 2026-12-13 | Choosing a workspace folder and replacing instructions also need confirmation | A folder gives access to its files, and replaced instructions can't be recovered |
| 27 | 2026-12-13 | `claude-code` runs the official `claude` CLI and shares its login, with the user's own settings left out | Subscriptions may only be used through Anthropic's own tools; a separate config folder would need a login per agent |
| 28 | 2026-12-13 | Subscription and API key are separate providers for `claude-code` | `claude` silently prefers an API key, which would cost money without the user choosing it |
| 29 | 2026-12-13 | The main agent can create agents on any runtime | Each agent should get the runtime and model that fit its work |
| 30 | 2026-12-13 | Sign-in is one password with a session cookie, set from the terminal | There is one user; it works on any phone or laptop without another service, and setting it in the browser would let a stranger get there first. Replaces #21 |
| 31 | 2026-12-13 | Docker instead of a systemd unit | Agents with a shell stay inside a container instead of on the VPS itself |
| 32 | 2026-12-13 | `claude` and `opencode` versions in Docker are fixed | Agent Hub reads their output, so an automatic update could break it |
| 33 | 2026-12-13 | The image is published on GHCR without a reverse proxy | Everyone can use the proxy and setup they already have |
| 34 | 2026-12-13 | Claude Code is installed after the first start, not shipped in the image | It is "all rights reserved", so we can't redistribute it; opencode is MIT |
| 35 | 2026-12-13 | Releases start from a button in GitHub Actions and take their version from `Cargo.toml` | The release only appears once the tested image is on GHCR |
| 36 | 2026-12-13 | The repository is public under the MIT licence | Anyone can use and change it, and the GHCR image can be pulled by everyone |
| 37 | 2026-12-13 | Landing page and user docs are a VitePress site on GitHub Pages, deployed after each release | Docs stay plain Markdown next to the code and describe the version people can pull; `docs/` is only for development |
| 38 | 2026-12-22 | Keep SQLite; don't move to PostgreSQL | One user and a small amount of history; one file to back up; the hub and `agentctl` share it without a database server. Revisit only for several users or several hub instances |
| 39 | 2026-12-22 | Two install paths: Docker (recommended) and Linux downloads with an install script and `agent-hub update` | Docker keeps agents inside a container; downloads make Docker optional for people who don't use it |
| 40 | 2026-12-22 | Agent Hub is a free, open-source product of The SoftPulze, and every doc, credit file and page says so | One clear owner and a consistent brand across SoftPulze products |
| 41 | 2026-12-22 | The goal is a tool that is easy to install, simple to use and easy to maintain, with full power | Most similar tools are complex; simplicity is what sets Agent Hub apart |
| 42 | 2026-12-22 | Stay on Laravel Rust; Agent Hub stays in beta until Laravel Rust has a stable release | The web layer is contained in `crates/web`, and Agent Hub's own maturity matches the framework's |
| 43 | 2026-12-22 | Require Rust 1.99 or newer (`rust-version` in `Cargo.toml`) | Laravel Rust 0.3 needs it; an older compiler otherwise fails with a long list of errors |
| 44 | 2026-12-22 | `agent-hub --version` is answered by Agent Hub itself, not by the web framework | Laravel Rust prints its own name and version there, and offers no way to change it |
| 45 | 2026-12-22 | The home page is a first-run checklist until the first agent exists; commands get the `docker compose exec hub` prefix when the hub runs in a container | A new user sees what is missing and the exact command, instead of an empty page; the container is detected by `/.dockerenv` |
| 46 | 2026-12-22 | Release downloads are static Linux builds (musl) for Intel/AMD and ARM, named without a version, with a `SHA256SUMS` file | They run on any Linux distribution, and `releases/latest/download/<name>` always finds the newest for the install script and `agent-hub update` |
| 47 | 2026-12-22 | `agent-hub update` replaces both programs from a checked download and refuses to run in Docker; Settings checks for a release at most once a day, and `AGENT_HUB_UPDATE_CHECK=off` turns that off | One command to update without Docker; Docker installs update by pulling the image, and the check only talks to GitHub |
| 48 | 2026-12-22 | UI tests: Vitest with Testing Library for logic and components, and one Playwright test that drives the real `agent-hub` binary with the fake opencode, on desktop and phone sizes | The chat logic is covered before it changes for live typing, and one end-to-end path proves the binary, API and UI work together without accounts or network |
| 49 | 2026-12-22 | Pieces of a reply travel as live-only updates; only the finished reply is saved | History stays one entry per reply, and a reload or a missed piece costs nothing because the saved reply replaces the draft |
| 50 | 2026-12-22 | opencode keeps showing finished replies for now; live typing for it would go through `opencode acp` | `opencode run` (2.5) has no partial output. ACP is a standard protocol over stdio that sends chunks, so it fits the one-process-per-turn design better than running opencode's server |
| 51 | 2026-12-22 | The hub polls once a second for what `agentctl` changes: new history rows, agent file times and agent locks | Keeps `agentctl` independent of the web layer and needs no new dependency; it starts with the first browser connection, so the terminal alone pays nothing |
| 52 | 2026-12-25 | A message waits for every earlier one, from any process, and each unfinished turn holds its own file lock | Polling one lock let a later message overtake an earlier one and mark it as stopped |
| 53 | 2026-12-25 | The data folder is only open to the user running Agent Hub, and is tightened at every start | It holds chats and keys, which other users of the same machine could read |
| 54 | 2026-12-25 | A broken agent or MCP file is reported next to the ones that work | One typo used to hide every agent |
| 55 | 2026-12-25 | An agent working in a terminal has its own status, without Stop or Confirm in the browser | Only the process that runs a turn can stop it or take an answer, so those buttons could only fail |
| 56 | 2026-12-25 | The website uses a newer Vite than VitePress 1 asks for | Vite 5 gets no more security fixes, and VitePress 2 is not stable yet |
| 57 | 2026-12-25 | The licence names The SoftPulze as the copyright holder | Agent Hub is a free, open-source product of The SoftPulze, so the licence credits it like every other place does (Ashok's decision) |
