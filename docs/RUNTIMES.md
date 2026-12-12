# Runtimes and providers

An agent picks a **runtime** (the CLI that actually runs it) and a **provider + model** inside that runtime.

| Runtime | Providers | Status |
|---|---|---|
| `opencode` | OpenCode Go, OpenCode Zen, OpenRouter, OpenAI API, ChatGPT Plus/Pro subscription | First (default: OpenCode Go) |
| `claude-code` | Claude Pro/Max subscription, Claude API key | Phase 5 |
| `codex` | ChatGPT subscription through OpenAI's own CLI | Optional, later |

## Claude subscription constraint

Anthropic does not allow Claude Pro/Max subscriptions to be used through third-party tools. OpenCode removed Claude subscription support in February 2026. For agents that should use a Claude subscription, Agent Hub runs the official `claude` CLI in headless mode (`claude-code` runtime).

## Credentials

- Each runtime keeps its own login (`opencode` → `/connect`, `claude` → its own login).
- Subscription logins need a one-time browser sign-in on the machine. On a VPS, use the CLI's login flow over SSH or copy credentials once.
- Agent Hub never writes API keys into `agent.yaml`.

## Notes

- Subscription plans are for personal use; several agents in parallel will reach rate limits faster.
- Adding a provider inside an existing runtime is a config change, not new code.
