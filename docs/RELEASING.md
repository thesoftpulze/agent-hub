# Releasing

1. Raise `version` in `Cargo.toml`, run `cargo check` to update `Cargo.lock`, push to `main` and wait for CI.
2. On GitHub, open **Actions → Release → Run workflow**.

The workflow refuses a version that is already released or a commit CI hasn't passed. Then it:

1. builds and tests the image on Intel/AMD and ARM
2. pushes it to `ghcr.io/thesoftpulze/agent-hub` as `<version>` and `latest`
3. builds static Linux downloads for Intel/AMD and ARM (`agent-hub-linux-<arch>.tar.gz`, with `agent-hub`, `agentctl`, the licence and README) and their `SHA256SUMS`
4. creates the GitHub release `v<version>` with those files attached
5. deploys the website and user docs

The download names carry no version, so `releases/latest/download/<name>` always points at the newest. The install script (`site/public/install.sh`) and `agent-hub update` rely on that. CI builds the same downloads on every push without keeping them.

## Website

`site/` holds the landing page and user docs (VitePress), published at <https://thesoftpulze.github.io/agent-hub/>. They describe the latest release, so they normally go out with one. To publish a correction sooner, run the **Site** workflow.

```bash
pnpm --dir site install
pnpm --dir site dev
```

## Build the image yourself

```bash
docker build --tag ghcr.io/thesoftpulze/agent-hub:latest .
```
