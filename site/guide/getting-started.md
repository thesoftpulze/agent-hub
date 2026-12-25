# Getting started

This runs Agent Hub on your own computer with Docker. It takes a few minutes. To reach it from anywhere, continue with [Put it on a server](./server). Without Docker, see [Install without Docker](./install).

You need Docker with Compose, and an account for at least one runtime: a provider that [opencode](https://opencode.ai) supports, or Claude.

## 1. Start the hub

Make a new folder and save this as `compose.yaml`:

<<< ../../compose.yaml

Then start it:

```bash
docker compose up --detach
```

## 2. Set your password

```bash
docker compose exec hub agent-hub password
```

It must have at least 12 characters. Nobody can sign in until it is set.

## 3. Sign in to a runtime

For opencode, pick your provider and follow the steps:

```bash
docker compose exec hub opencode auth login
```

For Claude, install Claude Code first. Its licence doesn't allow shipping it in the image:

```bash
docker compose exec hub install-claude-code
```

```bash
docker compose exec hub claude auth login
```

## 4. Create an agent

Open <http://localhost:8000> and sign in. Until you have an agent, the first page shows which runtimes are ready and the command for anything still missing, with a button to copy it.

Choose **New agent**, give it a name, a role and a model, and send it a message.

Next: [how agents work](./agents), or let [the main agent](./main-agent) create them for you.
