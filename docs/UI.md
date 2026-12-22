# UI

Status: agreed, including the look. Reference: [clickable mockups](https://claude.ai/artifact/PDx9Grc1v3kNbZi4kQDdgT) (private).

Groups are postponed. Their design stays here for later.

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
│ Activity         │  [ Message sam…              ] ■ ➤  │  [Edit] [New session] │
│ Library          │                                     │                       │
│ Settings         │                                     │                       │
└──────────────────┴─────────────────────────────────────┴──────────────────────┘
```

- **Sidebar:** main agent pinned at top, agents with status dots (idle, busy, error), groups, then Activity, Library and Settings. Each agent's second line shows what it is doing now, or its role when idle.
- **Chat:** your messages are bubbles on the right, agent replies sit on the left with name and avatar; streaming replies; each tool call is one collapsed line that can be expanded, with file edits showing an inline diff; stop button cancels the current turn.
- **Details panel:** agent config plus Edit, New session, Restart.
- **Mobile:** sidebar and details panel become drawers; chatting, stopping a turn and confirming actions all work on a phone.

## Screens

1. **Agent chat** (home).
2. **Group chat:** same view; member avatars in the header; @mentions in the input (no mention means everyone replies); each reply labelled with its agent.
3. **Create / edit agent:** full page with its own URL, in sections
   - Basics: name, role, colour
   - Instructions: editor for `AGENTS.md`
   - Model: runtime → provider → model (each dropdown filters the next; the model list has a search box)
   - Access: checkboxes for shared skills and MCP servers
4. **Library**
   - Skills: list, open `SKILL.md`, see which agents use each
   - MCP servers: define once, see which agents have each
   - Access matrix: agents × skills/MCP grid, tick to grant
5. **Main agent:** normal chat; actions appear as result cards ("✓ Created agent qa"); destructive actions and access grants show Confirm / Cancel first.
6. **Activity:** one feed across all agents (turns, tool calls, errors, main agent actions), filterable by agent.
7. **Settings:** detected runtimes and login status, data folder, sign-in, theme, and About (version, links, The SoftPulze credit).
   **First run:** until the first agent exists, the home page lists each runtime as ready, installed but not signed in, or missing, with the command to copy for each missing piece, then **New agent**.
8. **Sign in:** one password field; only shown when a password is required.

Extras: ⌘K command palette, dark mode by default.

## Look

Calm and modern: the chat is one rounded panel on a quieter background, soft fills instead of borders, one accent colour. Fonts: Geist, and Geist Mono for code.

| Token | Dark (default) | Light |
|---|---|---|
| Background (sidebar, details) | `#1b1c20` | `#eff0f3` |
| Panel | `#222429` | `#fbfbfc` |
| Raised (bubbles, cards, inputs) | `#2c2f35` | `#f0f1f5` |
| Text | `#d8dbe1` | `#30343d` |
| Muted text | `#a0a6b2` | `#5d6472` |
| Accent | `#a3b5ee` | `#4a62b3` |
| Error | `#e6a79c` | `#a1402f` |

Agent colours (shown as muted tints): sky `#86b4d8`, coral `#dba08c`, lilac `#b3a5dc`, moss `#a9bf83`, rose `#d79ab2`, mint `#86c2b1`. Main uses sand `#d3bb8b`.

## Decided

See [DECISIONS.md](DECISIONS.md) #10-15 for the reasons.

1. **Group replies:** only @mentioned agents reply; with no mention, every member does. Agent replies never trigger other agents.
2. **Create/edit agent:** full page.
3. **Main agent confirmation:** destructive actions and access grants (skills, MCP servers). Everything else runs directly.
4. **Mobile:** chat works on phones; Library and the access matrix are desktop-first.
5. **Extras in v1:** activity log and inline diffs. No workspace file browser.
6. **Look:** soft charcoal, muted colours, one periwinkle accent (see Look above).

## Built so far

Agent chat, main agent with confirmations, create/edit agent, Library, Activity, Settings, sign-in, ⌘K and both themes. What comes next is in [PLAN.md](PLAN.md).

Differences from the mockups:

- Claude Code replies appear word by word. opencode replies and all tool calls appear as each one finishes (see [RUNTIMES.md](RUNTIMES.md)).
- Skills and MCP servers are added as files; the Library shows them and manages access.
