# Install without Docker

[Docker](./getting-started) is the recommended way to run Agent Hub, because it keeps agents inside a container. If you'd rather run it straight on a Linux machine, one command installs it.

::: warning Agents act as your user
Without Docker, an agent with a shell can read and change anything your user account can: your files, keys and other projects. Run it as a separate user, or use Docker, if that matters to you. More in [Security](./security).
:::

## 1. Install Agent Hub

```bash
curl -fsSL https://thesoftpulze.github.io/agent-hub/install.sh | sh
```

The script picks the download for your processor (Intel/AMD or ARM), checks it against the release's checksums and puts `agent-hub` and `agentctl` in `~/.local/bin`. It doesn't need `sudo`. You can [read it first](https://thesoftpulze.github.io/agent-hub/install.sh).

To install a particular release or into another folder:

```bash
curl -fsSL https://thesoftpulze.github.io/agent-hub/install.sh \
  | AGENT_HUB_VERSION=0.2.0 AGENT_HUB_INSTALL_DIR=/opt/agent-hub sh
```

You can also download the archive for your processor from the [releases page](https://github.com/thesoftpulze/agent-hub/releases) and unpack it yourself.

## 2. Install a runtime

Install at least one, then sign in to it:

- [opencode](https://opencode.ai), then `opencode auth login`
- [Claude Code](https://code.claude.com), then `claude auth login`

## 3. Start the hub

```bash
agent-hub
```

Open <http://localhost:8000>. The first page shows which runtimes are ready and what is still missing. Set `SERVER_PORT` to use another port.

The hub only accepts connections from this machine. To reach it from elsewhere, set a password with `agent-hub password` and follow [Put it on a server](./server), using your own way to keep it running instead of Docker Compose.

## Update

```bash
agent-hub update
```

It downloads the latest release, checks it and replaces both programs. Restart the hub afterwards. `agent-hub update --check` only says whether a newer release exists.

**Settings** also shows when a new release is out. It asks GitHub at most once a day and sends nothing about you or your agents. To turn that off, start the hub with `AGENT_HUB_UPDATE_CHECK=off`.
