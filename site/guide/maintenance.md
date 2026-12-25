# Update and back up

## Update

These steps are for Docker. If you used the install script, run `agent-hub update` instead ([details](./install#update)). **Settings** shows when a new release is out.

```bash
docker compose pull
```

```bash
docker compose up --detach
```

This stops turns that are running. Your agents, history and sign-ins stay.

To stay on one version, replace `latest` in `compose.yaml` with a version from the [releases page](https://github.com/thesoftpulze/agent-hub/releases).

If you use Claude Code, run `install-claude-code` again after an update. It installs the version that release was tested with:

```bash
docker compose exec hub install-claude-code
```

## Back up

Everything worth keeping is in the `home` volume: agents, history, projects and runtime sign-ins. Stop the hub, save the volume, and start it again:

```bash
docker compose stop hub
```

```bash
docker compose run --rm --no-deps -T hub tar -cz -C /home/node . > agent-hub-backup.tar.gz
```

```bash
docker compose start hub
```

::: warning
The file contains your runtime sign-ins and keys. Store it somewhere safe.
:::

`docker compose down --volumes` deletes everything in the volume.

## Restore

This replaces everything in the hub with the backup. On a new server, first follow [Getting started](./getting-started) until the hub runs. Then put `agent-hub-backup.tar.gz` next to `compose.yaml` and stop the hub:

```bash
docker compose stop hub
```

Empty the volume:

```bash
docker compose run --rm --no-deps -T hub find /home/node -mindepth 1 -delete
```

Unpack the backup and start the hub:

```bash
docker compose run --rm --no-deps -T hub tar -xz -C /home/node < agent-hub-backup.tar.gz
```

```bash
docker compose start hub
```

## Without Docker

Your data is in `~/.agent-hub`. Stop the hub, then save the folder:

```bash
tar -cz -C ~ .agent-hub > agent-hub-backup.tar.gz
```

To restore it, stop the hub, move the current `~/.agent-hub` away and unpack the backup:

```bash
tar -xz -C ~ < agent-hub-backup.tar.gz
```

Runtime sign-ins and projects in other folders are not in this backup.
