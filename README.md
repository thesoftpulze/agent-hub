# Agent Hub

A small, self-hosted hub for running named AI agents side by side, each with its own role, runtime, provider and model, managed from the browser.

> Status: early setup. The workspace builds, but there are no features yet. See [docs/PLAN.md](docs/PLAN.md).

## What it does

- Create agents with a name, role and instructions
- Pick a runtime, provider and model per agent (OpenCode Go first)
- Keep skills and MCP servers in one shared place; give each agent only what it is allowed
- Chat with each agent one-to-one, or with a group of agents
- A main agent that can manage the others for you
- Runs on your own Linux machine or a VPS, browser UI first

## Development

Needs [rustup](https://rustup.rs); the toolchain comes from `rust-toolchain.toml`. CI runs the same checks:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --workspace --locked
cargo test --workspace --locked
```

## Docs

| File | What it covers |
|---|---|
| [docs/PLAN.md](docs/PLAN.md) | Goals, scope and build phases |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Stack, repository and data layout, core components |
| [docs/RUNTIMES.md](docs/RUNTIMES.md) | Runtimes, providers and the subscription constraints |
| [docs/DECISIONS.md](docs/DECISIONS.md) | Decision log |
| [docs/UI.md](docs/UI.md) | Agreed UI: layout, screens and behaviour |
