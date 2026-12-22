# Runtimes and providers

An agent picks a **runtime** (the CLI that actually runs it) and a **provider + model** inside that runtime.

| Runtime | Providers | Status |
|---|---|---|
| `opencode` | OpenCode Go, OpenCode Zen, OpenRouter, OpenAI API, ChatGPT Plus/Pro subscription | Works (default: OpenCode Go) |
| `claude-code` | `claude`: the account `claude` is signed in to, such as a Pro/Max subscription. `anthropic-api`: pay per use with `ANTHROPIC_API_KEY` | Works |
| `codex` | ChatGPT subscription through OpenAI's own CLI | Optional, later |

## Claude subscription constraint

Anthropic does not allow Claude Pro/Max subscriptions to be used through third-party tools. OpenCode removed Claude subscription support in February 2026. For agents that should use a Claude subscription, Agent Hub runs the official `claude` CLI in headless mode (`claude-code` runtime).

## How `opencode` is run

Each turn runs `opencode run --standalone --format json` (opencode 2.x) in the agent's workspace.

- `OPENCODE_CONFIG_DIR` points at `agents/<name>/opencode/`. It replaces the user's own `~/.config/opencode`, so personal MCP servers, instructions and custom providers are not visible to agents. Logins still work.
- Skills found elsewhere (such as `~/.agents/skills`) are denied; only granted ones are allowed.
- opencode also reads `opencode.json`, `.opencode/` and `AGENTS.md` from the workspace and its parent folders, so a project's own config applies to an agent working there.
- `run` cannot ask for permission: anything set to "ask" is rejected.
- Text and tool calls arrive once finished, not word by word: `opencode run` has no option for partial output. Live typing would need `opencode acp` (the Agent Client Protocol over stdio, which sends replies in chunks) or opencode's own server API. See [DECISIONS.md](DECISIONS.md) #50.

## How `claude-code` is run

Each turn runs the official, unmodified `claude --print --output-format stream-json` in the agent's workspace. Its settings, MCP servers and skill links are in `agents/<name>/claude/`.

- Your own Claude settings, skills, hooks, MCP servers, connectors, memory and `~/.claude/CLAUDE.md` are not visible to agents. The login is shared.
- A workspace's own `CLAUDE.md`, `AGENTS.md` and `.claude/` apply, including its hooks. Its `.mcp.json` does not. Only point an agent at folders you trust.
- The agent can run shell commands, and edit files in its workspace. File tools can't reach outside it, but the shell can. Anything that would ask for permission is refused.
- Replies arrive word by word (`--include-partial-messages`). The pieces go to the browser and `agentctl` as they come and are never saved; the whole reply is saved once it is finished.
- `AGENTS.md` is read again for every message, so changes apply to running conversations too.
- Models are `sonnet`, `opus`, `haiku` and `fable`, always the latest version of each. Which ones work depends on your plan.
- Agents on the `claude` provider never see `ANTHROPIC_API_KEY`, because `claude` would use the key instead of the subscription.
- Claude Code deletes conversations after 30 days without use by default. The agent then asks for a new session; the chat history in the hub stays.

## Stopping

Agent Hub asks the CLI to stop and waits for it, up to 5 seconds. The CLI then also stops the commands it was running, which would otherwise be left behind.

## Credentials

- Each runtime keeps its own login (`opencode auth login`, `claude auth login`).
- Subscription logins need a one-time browser sign-in on the machine. On a VPS, run the same commands inside the container (see [Getting started](../site/guide/getting-started.md)).
- Agent Hub never writes API keys into `agent.yaml`.

## Notes

- Subscription plans are for personal use; several agents in parallel will reach rate limits faster.
- Adding a provider inside an existing runtime is a config change, not new code.
