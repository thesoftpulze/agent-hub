#!/bin/sh
# Starts a throwaway hub for the browser test. Its `opencode` is the fake one the
# Rust tests use, so no account or network is needed.
set -eu
root="$(cd "$(dirname "$0")/../.." && pwd)"
work="$(mktemp -d)"
mkdir -p "$work/bin"
ln -s "$root/crates/agent-core/tests/fixtures/fake-opencode" "$work/bin/opencode"
PATH="$work/bin:$PATH"
AGENT_HUB_HOME="$work/home"
AGENT_HUB_UPDATE_CHECK=off
SERVER_PORT="${PORT:-8123}"
export PATH AGENT_HUB_HOME AGENT_HUB_UPDATE_CHECK SERVER_PORT
exec "${AGENT_HUB:-$root/target/debug/agent-hub}"
