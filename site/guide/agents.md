# Agents

An agent has a name, a role, a runtime and a model. Each one has its own conversation and works independently, so several can work at the same time. Messages to one agent wait their turn.

## Instructions

Two kinds of instructions apply together:

| | Where | What to put there |
|---|---|---|
| The agent's own | **Instructions** in the agent's settings | Who the agent is and how it should work, in any project |
| The project's | `AGENTS.md` in the project | Stack, commands and conventions, for every agent that works there |

Project files apply automatically. With an `AGENTS.md` at the top of a project and another in an inner folder, the inner one is added when the agent opens files there. If an agent mostly works in that inner folder, make it the workspace: both files then apply from the start.

::: tip Claude Code
If a project has both `CLAUDE.md` and `AGENTS.md`, Claude Code reads only `CLAUDE.md`. Add the line `@AGENTS.md` to it to include the other.
:::

## Workspace

The workspace is the folder an agent works in. Leave it empty and the agent gets a folder of its own.

To work on a real project, clone it inside the container:

```bash
docker compose exec hub git clone https://github.com/you/shop.git projects/shop
```

Then set the agent's workspace to `/home/node/projects/shop`.

For private repositories, use an access token or SSH key limited to those repositories. Agents with a shell can read it. To let agents commit, set a name and email once:

```bash
docker compose exec hub git config --global user.name "Your name"
```

```bash
docker compose exec hub git config --global user.email "you@example.com"
```

## Sessions

An agent remembers its conversation, also after a restart. **New session** starts over without the earlier context; the history stays visible. **Stop** ends the current turn.

Deleting an agent also deletes its instructions, its own workspace and its history. A project folder you chose as workspace is not deleted.
