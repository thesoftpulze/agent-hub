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

The hub only accepts connections from this machine.

## 4. Keep it running

`agent-hub` stops when you close its terminal. To start it with the machine, on a system with systemd, create `~/.config/systemd/user/agent-hub.service`:

```ini
[Unit]
Description=Agent Hub

[Service]
ExecStart=%h/.local/bin/agent-hub
Environment=PATH=%h/.local/bin:/usr/local/bin:/usr/bin:/bin
Environment=SERVER_SHUTDOWN_TIMEOUT=5
Restart=on-failure

[Install]
WantedBy=default.target
```

`PATH` must include the folders of `opencode` and `claude`; `which opencode claude` shows them. Then start it, and let it run while you're signed out:

```bash
systemctl --user enable --now agent-hub
```

```bash
loginctl enable-linger
```

`journalctl --user -u agent-hub` shows its messages.

## 5. Reach it from elsewhere

1. Set a password: `agent-hub password`.
2. Add your domain to the `[Service]` part of the file above, without `https://`:

   ```ini
   Environment=AGENT_HUB_DOMAIN=hub.example.com
   ```

3. Load the change and restart:

   ```bash
   systemctl --user daemon-reload && systemctl --user restart agent-hub
   ```

4. Put a reverse proxy with HTTPS in front, as in [Add the proxy](./server#add-the-proxy).

The hub then answers on that domain only.

## Update

```bash
agent-hub update
```

It downloads the latest release, checks it and replaces both programs. Restart the hub afterwards, with `systemctl --user restart agent-hub` if you set it up as above. `agent-hub update --check` only says whether a newer release exists.

**Settings** also shows when a new release is out. It asks GitHub at most once a day and sends nothing about you or your agents. To turn that off, start the hub with `AGENT_HUB_UPDATE_CHECK=off`.
