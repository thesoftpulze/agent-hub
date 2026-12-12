# Agent Hub

Personal, self-hosted, browser-first hub for running named AI agents in parallel. Early setup: the Cargo workspace is an empty skeleton.

## Read first

- docs/PLAN.md: goals, scope, build phases, open questions
- docs/ARCHITECTURE.md: stack, layout, core components
- docs/RUNTIMES.md: runtimes, providers, Claude subscription rule
- docs/DECISIONS.md: decision log (add a row for every new decision)
- docs/UI.md: agreed UI (layout, screens, look, mockups link)

## Current focus

Phase 0 (setup) in docs/PLAN.md. The UI and its mockups are agreed; see docs/UI.md.

## Working rules

- Keep things simple and well organised; clean separation of concerns.
- `agent-core` must never depend on the web layer.
- Record decisions in docs/DECISIONS.md and update the relevant doc.
