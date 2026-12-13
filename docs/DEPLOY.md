# Run it with Docker

The image `ghcr.io/thesoftpulze/agent-hub` contains Agent Hub, `opencode`, git, Node.js and Python, for Intel/AMD and ARM servers. It doesn't include a web server: you bring your own reverse proxy for HTTPS, such as Caddy, nginx or Traefik.

## Start it

In a new folder on the server, download [`compose.yaml`](../compose.yaml):

```bash
curl -fsSLO https://raw.githubusercontent.com/thesoftpulze/agent-hub/main/compose.yaml
```

Next to it, create `.env` with the domain your proxy serves Agent Hub on, without `https://`:

```ini
AGENT_HUB_DOMAIN=hub.example.com
```

Without `AGENT_HUB_DOMAIN` it only answers on `http://localhost:8000`, which is enough to try it on your own computer.

```bash
docker compose up --detach
```

```bash
docker compose exec hub agent-hub password
```

Nobody can sign in until that password is set. Use a long one from a password manager: whoever has it can run commands through your agents.

## Put it behind HTTPS

Compose publishes port 8000 on the server's loopback address only. Keep it that way: Docker's published ports bypass firewalls such as `ufw`, and the hub itself has no HTTPS.

The proxy must pass on the `Host` header, set `X-Forwarded-For` to the visitor's address, and not buffer responses.

Caddy does all of that by itself:

```
hub.example.com {
	reverse_proxy 127.0.0.1:8000
}
```

nginx, inside a `server` block that already has a certificate:

```nginx
location / {
    proxy_pass http://127.0.0.1:8000;
    proxy_http_version 1.1;
    proxy_set_header Connection "";
    proxy_set_header Host $host;
    proxy_set_header X-Forwarded-For $remote_addr;
    proxy_buffering off;
    proxy_read_timeout 1h;
}
```

If the proxy runs in Docker too, put both on one network and use `hub:8000` instead.

## Sign in to the runtimes

```bash
docker compose exec hub opencode auth login
```

Claude Code's licence doesn't let us ship it in the image, so install it once if you want Claude agents. It is kept in the data volume:

```bash
docker compose exec hub install-claude-code
```

```bash
docker compose exec hub claude auth login
```

**Settings** in the hub shows whether the runtimes are ready.

## Projects

Agents only see files inside the container. Clone projects there, then use the folder as an agent's workspace, for example `/home/node/projects/shop`:

```bash
docker compose exec hub git clone https://github.com/you/shop.git projects/shop
```

For private repositories, use an access token or SSH key limited to those repositories, because every agent with a shell can read it. Agents also need `git config --global user.name` and `user.email` to commit.

Skills and MCP servers go in `/home/node/.agent-hub/shared/`. Copy them in with `docker compose cp`. Variables that MCP files use, such as `${API_TOKEN}`, go in `.env`; run `docker compose up --detach` after changing it.

## Update

```bash
docker compose pull
```

```bash
docker compose up --detach
```

This stops turns that are running. To stay on one version, replace `latest` in `compose.yaml` with it, such as `0.1.0`. After an update, run `install-claude-code` again to get the Claude Code version that release was tested with.

## Back up

Everything worth keeping is in the `home` volume: agents, history, projects and runtime logins. The file contains credentials, so store it safely.

```bash
docker compose stop hub
```

```bash
docker compose run --rm --no-deps -T hub tar -cz -C /home/node . > agent-hub-backup.tar.gz
```

```bash
docker compose start hub
```

`docker compose down --volumes` deletes all of it.

## If something is wrong

- `docker compose logs hub` shows why it doesn't start.
- Every page says 403: the address you opened isn't `AGENT_HUB_DOMAIN`, or the proxy doesn't pass on `Host`.
- Forgot the password: run `docker compose exec hub agent-hub password` again. This signs out every browser.
- "Too many attempts": wait a minute. Each address gets 5 tries per minute.

## Publish a release

1. Raise `version` in `Cargo.toml` (and run `cargo check` to update `Cargo.lock`), then push to `main` and wait for CI.
2. On GitHub, open **Actions → Release → Run workflow**.

It builds and tests the image for both processor types, pushes it to GHCR as `<version>` and `latest`, then creates the GitHub release `v<version>`. It refuses a version that is already released or a commit CI hasn't passed.

To build the image yourself, run `docker build --tag ghcr.io/thesoftpulze/agent-hub:latest .` in the repository.
