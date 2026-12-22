FROM node:26-trixie-slim AS ui
WORKDIR /src/frontend
RUN npm install --global pnpm@12.29.0
COPY frontend/package.json frontend/pnpm-lock.yaml ./
RUN pnpm install --frozen-lockfile
COPY frontend ./
RUN pnpm build

FROM rust:1-trixie AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
COPY --from=ui /src/frontend/dist frontend/dist
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked \
    && install -D -t /out target/release/agent-hub target/release/agentctl

FROM node:26-trixie-slim
LABEL org.opencontainers.image.title="Agent Hub" \
      org.opencontainers.image.description="Run your own team of AI agents, side by side, on your own server. A free and open-source product of The SoftPulze." \
      org.opencontainers.image.vendor="The SoftPulze" \
      org.opencontainers.image.authors="The SoftPulze" \
      org.opencontainers.image.url="https://thesoftpulze.github.io/agent-hub/" \
      org.opencontainers.image.documentation="https://thesoftpulze.github.io/agent-hub/guide/getting-started" \
      org.opencontainers.image.licenses=MIT
ARG OPENCODE_VERSION=2.5.1
RUN apt-get update \
    && apt-get install --yes --no-install-recommends \
        ca-certificates curl git jq openssh-client procps python3 ripgrep \
    && rm -rf /var/lib/apt/lists/*
RUN npm install --global --allow-scripts=@opencode/cli "@opencode/cli@$OPENCODE_VERSION" \
    && opencode --version
COPY docker/install-claude-code /usr/local/bin/
COPY --from=build /out/ /usr/local/bin/
ENV AGENT_HUB_DOMAIN=localhost \
    SERVER_HOST=0.0.0.0 \
    SERVER_SHUTDOWN_TIMEOUT=5 \
    CLAUDE_CODE_VERSION=2.1.330 \
    DISABLE_AUTOUPDATER=1 \
    OPENCODE_DISABLE_AUTOUPDATE=1 \
    NPM_CONFIG_PREFIX=/home/node/.local \
    PATH=$PATH:/home/node/.local/bin
USER node
WORKDIR /home/node
VOLUME /home/node
EXPOSE 8000
HEALTHCHECK --start-period=30s --start-interval=1s \
    CMD curl --fail --silent --output /dev/null http://localhost:8000/up
CMD ["agent-hub"]
