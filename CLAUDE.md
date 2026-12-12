# Agent Hub

Personal, self-hosted, browser-first hub for running named AI agents in parallel. Early stage: one-to-one chat works in the browser (`web` + `frontend`) and the terminal (`agentctl`) with the `opencode` runtime. No groups, main agent or auth yet.

## Read first

- docs/PLAN.md: goals, scope, build phases, open questions
- docs/ARCHITECTURE.md: stack, layout, core components
- docs/RUNTIMES.md: runtimes, providers, Claude subscription rule
- docs/DECISIONS.md: decision log (add a row for every new decision)
- docs/UI.md: agreed UI (layout, screens, look, mockups link)

## Current focus

Phase 4 (groups + main agent) in docs/PLAN.md. The UI for both is agreed; see docs/UI.md.

## Working rules

- Keep things simple and well organised; clean separation of concerns.
- `agent-core` must never depend on the web layer.
- Record decisions in docs/DECISIONS.md and update the relevant doc.
