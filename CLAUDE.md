# Agent Hub

Personal, self-hosted, browser-first hub for running named AI agents in parallel. Early stage: one-to-one chat works in the browser (`web` + `frontend`) and the terminal (`agentctl`) with the `opencode` and `claude-code` runtimes, and a main agent manages the others. Sign-in is one password; it ships as a Docker image on GHCR. Groups are postponed.

## Read first

- docs/PLAN.md: goals, scope, build phases, open questions
- docs/ARCHITECTURE.md: stack, layout, core components
- docs/RUNTIMES.md: runtimes, providers, Claude subscription rule
- docs/DECISIONS.md: decision log (add a row for every new decision)
- docs/RELEASING.md: publishing the image, release and website
- site/: landing page and user docs; update them when behaviour changes
- docs/UI.md: agreed UI (layout, screens, look, mockups link)

## Current focus

Phase 5 in docs/PLAN.md: `claude-code`, sign-in and the Docker image are done; the first release and the VPS are next.

## Working rules

- Keep things simple and well organised; clean separation of concerns.
- `agent-core` must never depend on the web layer.
- Record decisions in docs/DECISIONS.md and update the relevant doc.
