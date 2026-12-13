# Put it on a server

The image `ghcr.io/thesoftpulze/agent-hub` runs on Intel/AMD and ARM Linux servers. It has no HTTPS of its own: you put your own reverse proxy in front, such as Caddy, nginx or Traefik.

## Set your domain

Follow [Getting started](./getting-started) on the server. Before starting it, create `.env` next to `compose.yaml`, with your domain and without `https://`:

```ini
AGENT_HUB_DOMAIN=hub.example.com
```

The hub then answers on that domain only. Run `docker compose up --detach` after every change to `.env`.

## Add the proxy

Compose opens port 8000 on the server itself only, not to the internet. Keep it that way: ports published by Docker bypass firewalls such as `ufw`.

The proxy must pass on the `Host` header, set `X-Forwarded-For` to the visitor's address, and not buffer responses.

::: code-group

```txt [Caddy]
hub.example.com {
	reverse_proxy 127.0.0.1:8000
}
```

```nginx [nginx]
# Inside a server block that already has a certificate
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

:::

If the proxy runs in Docker too, put both on one network and use `hub:8000`.

## If something is wrong

| What you see | What to do |
|---|---|
| The container doesn't start | Read `docker compose logs hub` |
| Every page says 403 | Open the exact domain from `AGENT_HUB_DOMAIN`, and check that the proxy passes on `Host` |
| You forgot the password | Run `docker compose exec hub agent-hub password` again. This signs out every browser |
| "Too many attempts" | Wait a minute. Each address gets 5 tries per minute |
