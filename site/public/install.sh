#!/bin/sh
# Installs Agent Hub, a free and open-source product of The SoftPulze.
# https://github.com/thesoftpulze/agent-hub
#
#   curl -fsSL https://thesoftpulze.github.io/agent-hub/install.sh | sh
#
# Settings, all optional:
#   AGENT_HUB_VERSION      a release such as 0.2.0 (default: the latest)
#   AGENT_HUB_INSTALL_DIR  where the programs go (default: ~/.local/bin)
set -eu

repository="thesoftpulze/agent-hub"
version="${AGENT_HUB_VERSION:-latest}"
folder="${AGENT_HUB_INSTALL_DIR:-$HOME/.local/bin}"

fail() {
  printf 'agent-hub install: %s\n' "$1" >&2
  exit 1
}

[ "$(uname -s)" = Linux ] || fail "release downloads are made for Linux only; use Docker on other systems"
case "$(uname -m)" in
  x86_64 | amd64) arch=amd64 ;;
  aarch64 | arm64) arch=arm64 ;;
  *) fail "no download for $(uname -m); build from source instead" ;;
esac

if command -v curl >/dev/null 2>&1; then
  fetch() { curl --fail --silent --show-error --location --output "$2" "$1"; }
elif command -v wget >/dev/null 2>&1; then
  fetch() { wget --quiet --output-document "$2" "$1"; }
else
  fail "needs curl or wget"
fi
if command -v sha256sum >/dev/null 2>&1; then
  sum() { sha256sum "$1" | cut -d ' ' -f 1; }
elif command -v shasum >/dev/null 2>&1; then
  sum() { shasum -a 256 "$1" | cut -d ' ' -f 1; }
else
  fail "needs sha256sum or shasum to check the download"
fi

if [ "$version" = latest ]; then
  base="https://github.com/$repository/releases/latest/download"
else
  base="https://github.com/$repository/releases/download/v${version#v}"
fi
archive="agent-hub-linux-$arch.tar.gz"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

printf 'Downloading Agent Hub (%s, %s)...\n' "$version" "$arch"
fetch "$base/$archive" "$work/$archive" || fail "couldn't download $base/$archive"
fetch "$base/SHA256SUMS" "$work/SHA256SUMS" || fail "couldn't download $base/SHA256SUMS"

expected="$(grep " \*\{0,1\}$archive\$" "$work/SHA256SUMS" | cut -d ' ' -f 1)"
[ -n "$expected" ] || fail "SHA256SUMS doesn't list $archive"
[ "$(sum "$work/$archive")" = "$expected" ] || fail "the download doesn't match its checksum; nothing was installed"

tar -xzf "$work/$archive" -C "$work"
mkdir -p "$folder"
for program in agent-hub agentctl; do
  install -m 755 "$work/$program" "$folder/$program.new"
  mv -f "$folder/$program.new" "$folder/$program"
done

printf '\n%s\n' "$("$folder/agent-hub" --version) is installed in $folder."
case ":$PATH:" in
  *":$folder:"*) ;;
  *) printf '\nAdd it to your PATH, for example in ~/.profile:\n  export PATH="%s:$PATH"\n' "$folder" ;;
esac
cat <<'NEXT'

Next:
  1. Install at least one runtime and sign in to it:
     opencode     https://opencode.ai          then: opencode auth login
     Claude Code  https://code.claude.com      then: claude auth login
  2. Start the hub:  agent-hub
  3. Open http://localhost:8000

Agents can run commands as your user. Running Agent Hub in Docker keeps them
inside a container instead: https://thesoftpulze.github.io/agent-hub/guide/getting-started

Update later with:  agent-hub update
NEXT
