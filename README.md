<p align="center">
  <img src="frontend/public/favicon.svg" width="88" height="88" alt="Agent Hub logo" />
</p>

<h1 align="center">Agent Hub</h1>

<p align="center">
  Run your own team of AI agents, side by side, on your own server.<br />
  <a href="https://thesoftpulze.github.io/agent-hub/">Website</a> ·
  <a href="https://thesoftpulze.github.io/agent-hub/guide/getting-started">Docs</a> ·
  <a href="https://github.com/thesoftpulze/agent-hub/releases">Releases</a>
</p>

<p align="center">
  <a href="https://github.com/thesoftpulze"><img src="brand/thesoftpulze-mark.svg" width="18" height="18" alt="" /></a>
  A free and open-source product of <a href="https://github.com/thesoftpulze"><strong>The SoftPulze</strong></a>
</p>

A small, self-hosted hub for running named AI agents side by side, each with its own role, runtime, provider and model, managed from the browser.

> Status: beta. You can create agents and chat with them in the browser or the terminal, and let a main agent manage them for you. See [docs/PLAN.md](docs/PLAN.md).

## What it does

- Create agents with a name, role and instructions
- Pick a runtime, provider and model per agent (OpenCode Go first)
- Keep skills and MCP servers in one shared place; give each agent only what it is allowed
- Chat with each agent one-to-one
- A main agent that manages the others for you and asks before risky changes
- Runs on your own Linux machine or a VPS, browser UI first

## Try it

On Linux, install the latest release with one command, then run `agent-hub`:

```bash
curl -fsSL https://thesoftpulze.github.io/agent-hub/install.sh | sh
```

Docker keeps agents inside a container and is the recommended way on a server; see the [documentation](https://thesoftpulze.github.io/agent-hub/). Update an install made with the script with `agent-hub update`.

### From source

Needs at least one agent CLI on your `PATH`, signed in: [opencode](https://opencode.ai) 2.x or [Claude Code](https://code.claude.com). Also needs [rustup](https://rustup.rs), Node.js and [pnpm](https://pnpm.io) to build.

```bash
pnpm --dir frontend install
pnpm --dir frontend build
cargo build
target/debug/agent-hub
```

Open <http://localhost:8000>. Set `SERVER_PORT` to use another port. The hub only accepts connections from the same machine; run `target/debug/agent-hub password` if it should also ask for a password.

The same agents work from the terminal:

```bash
target/debug/agentctl agent create sam --role "Backend developer" --model glm-5.3
target/debug/agentctl chat sam "Introduce yourself"
target/debug/agentctl history sam
```

Each chat continues the agent's last session; add `--new` to start over. `opencode models` lists opencode's models. For a Claude agent, add `--runtime claude-code` and use `sonnet`, `opus`, `haiku` or `fable` as the model. Data lives in `~/.agent-hub`; change it with `--home` or `AGENT_HUB_HOME`.

## Development

The Rust toolchain comes from `rust-toolchain.toml` and must be 1.99 or newer (`rustup update stable`). For UI work, run `target/debug/agent-hub` and `pnpm --dir frontend dev`, which reloads on save and forwards API calls to port 8000. The UI is built into the binary, so run `pnpm --dir frontend build` before `cargo build`.

CI runs the same checks:

```bash
pnpm --dir frontend check
pnpm --dir frontend test
pnpm --dir frontend build
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --workspace --locked
cargo test --workspace --locked
pnpm --dir frontend exec playwright install chromium   # once
pnpm --dir frontend test:browser
```

The browser test starts `target/debug/agent-hub` with a fake opencode, so it needs no account.

## Docs

| File | What it covers |
|---|---|
| [docs/PLAN.md](docs/PLAN.md) | Goal, scope and current plan |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Stack, repository and data layout, core components |
| [docs/RUNTIMES.md](docs/RUNTIMES.md) | Runtimes, providers and the subscription constraints |
| [docs/RELEASING.md](docs/RELEASING.md) | Publishing the image, release and website |
| [docs/DECISIONS.md](docs/DECISIONS.md) | Decision log |
| [docs/UI.md](docs/UI.md) | Agreed UI: layout, screens and behaviour |
| [docs/BRAND.md](docs/BRAND.md) | How Agent Hub names and credits The SoftPulze |

## Contributing

Bug reports, ideas and pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md), and report security problems as [SECURITY.md](SECURITY.md) explains.

## About The SoftPulze

Agent Hub is made and maintained by [The SoftPulze](https://github.com/thesoftpulze), which builds free and open-source tools for developers.

## Licence

[MIT](LICENSE)
