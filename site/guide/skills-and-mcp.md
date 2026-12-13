# Skills and MCP servers

You define skills and MCP servers once, then choose which agents may use each. An agent only sees what it was given.

They are files in `/home/node/.agent-hub/shared/` inside the container. The **Library** page lists them and lets you grant access.

## Add a skill

A skill is a folder with a `SKILL.md`:

```md
---
name: release-notes
description: Writes release notes from the git history
---

Read the commits since the last tag and group them by…
```

Copy it in. The first command is only needed once:

```bash
docker compose exec hub mkdir -p .agent-hub/shared/skills .agent-hub/shared/mcp
```

```bash
docker compose cp release-notes hub:/home/node/.agent-hub/shared/skills/
```

## Add an MCP server

One YAML file per server, named after it. A server that runs as a program:

```yaml
type: local
command: [npx, -y, some-mcp-server]
env:
  API_TOKEN: ${API_TOKEN}
```

A server on the web:

```yaml
type: remote
url: https://mcp.example.com
headers:
  Authorization: Bearer ${MCP_TOKEN}
```

```bash
docker compose cp github.yaml hub:/home/node/.agent-hub/shared/mcp/
```

Put the values for `${API_TOKEN}` and similar in `.env`, then run `docker compose up --detach`.
