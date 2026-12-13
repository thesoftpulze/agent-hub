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
ARG CLAUDE_CODE_VERSION=2.1.330
ARG OPENCODE_VERSION=2.5.1
RUN apt-get update \
    && apt-get install --yes --no-install-recommends \
        ca-certificates curl git jq openssh-client procps python3 ripgrep \
    && rm -rf /var/lib/apt/lists/*
RUN npm install --global --allow-scripts=@anthropic-ai/claude-code,@opencode/cli \
        "@anthropic-ai/claude-code@$CLAUDE_CODE_VERSION" \
        "@opencode/cli@$OPENCODE_VERSION" \
    && claude --version \
    && opencode --version
COPY --from=build /out/ /usr/local/bin/
ENV SERVER_HOST=0.0.0.0 \
    SERVER_SHUTDOWN_TIMEOUT=5 \
    DISABLE_AUTOUPDATER=1 \
    OPENCODE_DISABLE_AUTOUPDATE=1
USER node
WORKDIR /home/node
EXPOSE 8000
HEALTHCHECK --start-period=30s --start-interval=1s \
    CMD curl --fail --silent --output /dev/null http://localhost:8000/up
CMD ["agent-hub"]
