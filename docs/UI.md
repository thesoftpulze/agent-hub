# UI (draft, under discussion)

Status: proposal. Decisions at the bottom are still open.

## Layout

Slack-style, three columns: sidebar, chat in the middle, a details panel on the right that can be toggled.

```
┌──────────────────┬─────────────────────────────────────┬──────────────────────┐
│ Agent Hub    ⌘K  │  # sam · Backend developer     ⓘ   │  sam                  │
│                  │─────────────────────────────────────│  Backend developer    │
│ ★ Main           │                                     │  ● idle               │
│                  │  You: add a /health route           │                       │
│ AGENTS        +  │                                     │  Runtime  opencode    │
│ ● sam            │  sam: Done. I added the route and   │  Provider OpenCode Go │
│ ◐ ria   (busy)   │       a test.                       │  Model    <model>     │
│ ○ qa             │       ▸ Edited routes/api.rs        │                       │
│                  │       ▸ Ran cargo test (passed)     │  Skills               │
│ GROUPS        +  │                                     │  ✓ deploy-laravel     │
│ # backend-team   │                                     │  MCP                  │
│                  │                                     │  ✓ github             │
│──────────────────│─────────────────────────────────────│                       │
│ Library          │  [ Message sam…              ] ■ ➤  │  [Edit] [New session] │
│ Settings         │                                     │                       │
└──────────────────┴─────────────────────────────────────┴──────────────────────┘
```

- **Sidebar:** main agent pinned at top, agents with status dots (idle, busy, error), groups, then Library and Settings.
- **Chat:** streaming replies; each tool call is one collapsed line that can be expanded; stop button cancels the current turn.
- **Details panel:** agent config plus Edit, New session, Restart.

## Screens

1. **Agent chat** (home).
2. **Group chat:** same view; member avatars in the header; @mentions in the input; each reply labelled with its agent.
3. **Create / edit agent:** side sheet with sections
   - Basics: name, role, colour
   - Instructions: editor for `AGENTS.md`
   - Model: runtime → provider → model (each dropdown filters the next)
   - Access: checkboxes for shared skills and MCP servers
4. **Library**
   - Skills: list, open `SKILL.md`, see which agents use each
   - MCP servers: define once, see which agents have each
   - Access matrix: agents × skills/MCP grid, tick to grant
5. **Main agent:** normal chat; actions appear as result cards ("✓ Created agent qa"); destructive actions show Confirm / Cancel first.
6. **Settings:** detected runtimes and login status, data folder, auth, theme.

Extras: ⌘K command palette, dark mode by default.

## Open decisions

1. Who replies in a group? Proposal: only @mentioned agents; no mention → everyone. Alternative: main agent routes.
2. Create/edit agent as a side sheet (proposal) or a full page?
3. Main agent: confirm only destructive actions (proposal) or everything?
4. Mobile-friendly from the start, or desktop only for v1?
5. Missing pieces? e.g. workspace file browser, diff view, activity log.

## Next step

Answer the open decisions, finalise this file, then make clickable mockups before building.
