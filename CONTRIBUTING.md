# Contributing to Agent Hub

Thanks for helping. Agent Hub is a free, open-source product of [The SoftPulze](https://github.com/thesoftpulze), and contributions of every size are welcome: bug reports, docs fixes, tests and features.

## The idea behind it

Agent Hub should stay easy to install, simple to use and easy to maintain, without losing power. When you propose something, say how it keeps that promise. A small change that removes a step for users is worth more than a big one that adds a setting.

## Before you start

- **Bugs:** open an issue with the bug report form. Include your version (`agent-hub --version`), how you installed it and the steps to see the problem.
- **Ideas and bigger changes:** open an issue first, so we can agree on the approach before you write the code.
- **Security problems:** don't open an issue. Follow [SECURITY.md](SECURITY.md).

## Set up

You need [rustup](https://rustup.rs) (Rust 1.99 or newer), Node.js and [pnpm](https://pnpm.io).

```bash
pnpm --dir frontend install
pnpm --dir frontend build
cargo build
target/debug/agent-hub
```

For UI work, run `pnpm --dir frontend dev` next to the hub; it reloads on save and forwards API calls to port 8000.

## How the code is organised

| Folder | What it holds |
|---|---|
| `crates/agent-core` | Agents, runtimes, the supervisor and history. No web code. |
| `crates/agentctl` | The terminal tool, on top of agent-core |
| `crates/web` | The HTTP API, live updates and the embedded UI (binary: `agent-hub`) |
| `frontend` | The browser UI (React, Vite, shadcn/ui) |
| `site` | The website and user docs |
| `docs` | Notes for developers: plan, architecture, decisions |

One rule matters most: **agent-core never depends on the web layer.** Read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) before a larger change.

## Check your change

CI runs these, and a pull request needs them to pass:

```bash
pnpm --dir frontend check
pnpm --dir frontend test
pnpm --dir frontend build
pnpm --dir site install   # once
pnpm --dir site build
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
pnpm --dir frontend exec playwright install chromium   # once
pnpm --dir frontend test:browser
```

## Pull requests

- Keep one change per pull request, and keep it small where you can.
- Add or update tests for what you change.
- If behaviour changes, update the user docs in `site/` and the developer notes in `docs/`.
- If you made a design decision, add a row to [docs/DECISIONS.md](docs/DECISIONS.md).
- Write commit messages in the [Conventional Commits](https://www.conventionalcommits.org) style, for example `fix: keep the chat scrolled to the bottom on phones`.
- Name The SoftPulze as described in [docs/BRAND.md](docs/BRAND.md) in anything that credits the project.

By contributing, you agree that your work is released under the project's [MIT licence](LICENSE).
