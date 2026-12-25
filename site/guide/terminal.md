# Terminal commands

`agentctl` works with the same agents as the browser. In Docker, put `docker compose exec hub` in front:

```bash
docker compose exec hub agentctl chat sam "Introduce yourself"
```

| Command | What it does |
|---|---|
| `agentctl agent create sam --role "Backend developer" --model glm-5.3` | Create an agent. Add `--runtime claude-code` for Claude |
| `agentctl agent list` | List agents |
| `agentctl agent show sam` | Show an agent's settings |
| `agentctl agent delete sam` | Delete an agent |
| `agentctl chat sam "…"` | Send a message and print the reply. `--new` starts a new session |
| `agentctl history sam` | Show the latest messages |
| `agentctl skill link sam release-notes` | Give a skill. `unlink` takes it away |
| `agentctl mcp allow sam github` | Give an MCP server. `deny` takes it away |

Chats and changes made in the terminal show up in an open browser within a second, and the agent shows as busy while it works. Stop such a chat with Ctrl-C in its terminal, and answer the main agent's questions there; the browser can't do either.

`agent-hub password` sets or changes the sign-in password.
