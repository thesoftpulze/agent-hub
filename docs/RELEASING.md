# Releasing

1. Raise `version` in `Cargo.toml`, run `cargo check` to update `Cargo.lock`, push to `main` and wait for CI.
2. On GitHub, open **Actions → Release → Run workflow**.

The workflow refuses a version that is already released or a commit CI hasn't passed. Then it:

1. builds and tests the image on Intel/AMD and ARM
2. pushes it to `ghcr.io/thesoftpulze/agent-hub` as `<version>` and `latest`
3. creates the GitHub release `v<version>`
4. deploys the website and user docs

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
