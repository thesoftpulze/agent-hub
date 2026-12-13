# Agent Hub

Personal, self-hosted, browser-first hub for running named AI agents in parallel. Early stage: one-to-one chat works in the browser (`web` + `frontend`) and the terminal (`agentctl`) with the `opencode` and `claude-code` runtimes, and a main agent manages the others. Sign-in is one password; it runs on a VPS with Docker Compose. Groups are postponed.

## Read first

- docs/PLAN.md: goals, scope, build phases, open questions
- docs/ARCHITECTURE.md: stack, layout, core components
- docs/RUNTIMES.md: runtimes, providers, Claude subscription rule
- docs/DECISIONS.md: decision log (add a row for every new decision)
- docs/DEPLOY.md: running it on a VPS with Docker
- docs/UI.md: agreed UI (layout, screens, look, mockups link)

## Current focus

Phase 5 in docs/PLAN.md: `claude-code`, sign-in and the Docker setup are done; the first deploy to the VPS is next.

## Working rules

- Keep things simple and well organised; clean separation of concerns.
- `agent-core` must never depend on the web layer.
- Record decisions in docs/DECISIONS.md and update the relevant doc.
