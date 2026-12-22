# Security policy

Agent Hub is a free, open-source product of [The SoftPulze](https://github.com/thesoftpulze). Agents in Agent Hub can run commands, so we take security reports seriously.

## Reporting a problem

Please don't open a public issue. Report it privately through GitHub instead: open the repository's **Security** tab and choose **Report a vulnerability**.

Include what you found, how to reproduce it, and the version (`agent-hub --version`) and install method (Docker or download). We'll confirm we received it and keep you updated until it's fixed.

## Supported versions

Agent Hub is in beta. Fixes go into the latest release only, so update to the newest version before reporting.

## What counts

Anything that lets someone reach a hub without the password, drive agents from another website, read another agent's secrets through the hub, or skip the main agent's confirmations. How far agents with a shell can reach is described in the [security guide](https://thesoftpulze.github.io/agent-hub/guide/security). An agent doing what that guide says it can do isn't a vulnerability.
