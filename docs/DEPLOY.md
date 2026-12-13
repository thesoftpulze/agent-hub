# Run it on a VPS

Docker Compose runs two containers: `hub` (Agent Hub with `opencode`, `claude`, git, Node.js and Python) and `caddy`, which gets an HTTPS certificate and is the only one reachable from the internet.

## You need

- A Linux VPS with Docker and its Compose plugin. Building compiles the Rust code; on a server with less than about 4 GB of memory, add swap first.
- A domain or subdomain whose DNS record points at the VPS.
- Ports 80 and 443 open and not used by another web server.

## First start

Clone the repository on the VPS, then in its folder:

```bash
cp .env.example .env
```

Set `AGENT_HUB_DOMAIN` in `.env` to your domain, without `https://`. Then:

```bash
docker compose up --build --detach
```

```bash
docker compose exec hub agent-hub password
```

Nobody can sign in until that password is set. Use a long one from a password manager: whoever has it can run commands through your agents.

Sign in to the runtimes you want to use:

```bash
docker compose exec hub opencode auth login
```

```bash
docker compose exec hub claude auth login
```

Open your domain and sign in. **Settings** shows whether both runtimes are ready.

## Projects

Agents only see files inside the container. Clone projects there, then use the folder as an agent's workspace, for example `/home/node/projects/shop`:

```bash
docker compose exec hub git clone https://github.com/you/shop.git projects/shop
```

For private repositories, use an access token or SSH key limited to those repositories, because every agent with a shell can read it. Agents also need `git config --global user.name` and `user.email` to commit.

Skills and MCP servers go in `/home/node/.agent-hub/shared/`. Copy them in with `docker compose cp`. Variables that MCP files use, such as `${API_TOKEN}`, go in `.env`; run `docker compose up --detach` after changing it.

## Update

```bash
git pull
```

```bash
docker compose up --build --detach
```

The versions of `claude` and `opencode` are set at the top of the last stage in the `Dockerfile`. Updating stops turns that are running.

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

- `docker compose logs hub` and `docker compose logs caddy` show why a container doesn't start. Caddy can't get a certificate until DNS points at the server and port 80 is open.
- Forgot the password: run `docker compose exec hub agent-hub password` again. This signs out every browser.
- "Too many attempts": wait a minute. Each address gets 5 tries per minute.
