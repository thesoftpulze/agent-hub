# Decision log

| # | Date | Decision | Why |
|---|---|---|---|
| 1 | 2026-12-13 | Build a small custom hub instead of adopting OpenClaw or AI Maestro | Both felt too complex and overloaded for the need |
| 2 | 2026-12-13 | Rust backend, Laravel Rust for the web layer only | Good fit for parallel long-running processes and single-binary deploys; beta risk is acceptable for personal use and contained to `web/` |
| 3 | 2026-12-13 | React + Vite + shadcn/ui frontend, embedded in the binary | Familiar, clean components, one-file deploys |
| 4 | 2026-12-13 | Definitions as files, history in SQLite | Easy to read, edit and version; simple storage |
| 5 | 2026-12-13 | Shared skills symlinked per agent; MCP defined once and generated per runtime | No duplication; runtimes use different MCP config formats |
| 6 | 2026-12-13 | Runtime adapter layer; `opencode` with OpenCode Go first | Covers most providers with one runtime |
| 7 | 2026-12-13 | Claude subscription only through the official `claude` CLI | Anthropic's terms forbid subscriptions in third-party tools |
| 8 | 2026-12-13 | Linux and browser first | Keeps v1 small |
| 9 | 2026-12-13 | Discuss UI before building | Avoid rework |
| 10 | 2026-12-13 | In groups, only @mentioned agents reply; no mention means everyone; agent replies never trigger agents | Predictable, no reply loops, saves rate limit |
| 11 | 2026-12-13 | Create/edit agent is a full page, not a side sheet | Room for the `AGENTS.md` editor and access lists; linkable; works on mobile |
| 12 | 2026-12-13 | Main agent needs confirmation for destructive actions and access grants | A grant can expose things like GitHub or a database; routine setup stays fast |
| 13 | 2026-12-13 | Chat works on mobile in v1; Library and access matrix are desktop-first | Useful from a phone without designing every screen twice |
| 14 | 2026-12-13 | v1 includes an activity log and inline diffs, no workspace file browser | Helps follow parallel agents; an editor or SSH covers browsing files |
| 15 | 2026-12-13 | Soft charcoal look with muted agent colours, one periwinkle accent, Geist; light theme too | Easy on the eyes and modern; the first green and brass version was too strong |
