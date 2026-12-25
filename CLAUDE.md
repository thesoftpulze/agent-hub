# Agent Hub

Free, open-source product of The SoftPulze: a self-hosted, browser-first hub for running named AI agents in parallel. Beta: one-to-one chat works in the browser (`web` + `frontend`) and the terminal (`agentctl`) with the `opencode` and `claude-code` runtimes, and a main agent manages the others. Sign-in is one password; it ships as a Docker image on GHCR. Groups are postponed.

## Read first

- docs/PLAN.md: goal, scope, current plan
- docs/ARCHITECTURE.md: stack, layout, core components
- docs/RUNTIMES.md: runtimes, providers, Claude subscription rule
- docs/DECISIONS.md: decision log (add a row for every new decision)
- docs/RELEASING.md: publishing the image, release and website
- site/: landing page and user docs; update them when behaviour changes
- docs/UI.md: agreed UI (layout, screens, look, mockups link)
- docs/BRAND.md: how Agent Hub names and credits The SoftPulze

## Current focus

The current plan in docs/PLAN.md, phase by phase. Phases 0, 1 and 3 to 6 are built, except the licence holder, which waits for Ashok. Phase 8 lacks a code of conduct and starter issues. Next is phase 2, our own VPS, then phase 7, Telegram.

## Working rules

- Keep things simple and well organised; clean separation of concerns.
- Aim for easy to install, simple to use and easy to maintain, without losing power.
- `agent-core` must never depend on the web layer.
- Record decisions in docs/DECISIONS.md and update the relevant doc.
- Agent Hub is a free, open-source product of The SoftPulze. Every new doc, page, release note, credit file and package listing names and credits "The SoftPulze", spelled exactly so (see docs/BRAND.md).
