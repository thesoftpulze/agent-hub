# Agent Hub

Personal, self-hosted, browser-first hub for running named AI agents in parallel. Planning stage: no code yet.

## Read first

- docs/PLAN.md: goals, scope, build phases, open questions
- docs/ARCHITECTURE.md: stack, layout, core components
- docs/RUNTIMES.md: runtimes, providers, Claude subscription rule
- docs/DECISIONS.md: decision log (add a row for every new decision)
- docs/UI.md: UI proposal, currently being discussed

## Current focus

UI discussion. Work through the open decisions in docs/UI.md with the user before writing code.

## Working rules

- Keep things simple and well organised; clean separation of concerns.
- `agent-core` must never depend on the web layer.
- Record decisions in docs/DECISIONS.md and update the relevant doc.
