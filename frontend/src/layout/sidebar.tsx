import type { ReactNode } from "react"
import { PlusIcon, SearchIcon } from "lucide-react"
import { Link, NavLink } from "react-router"
import { Avatar } from "@/agents/avatar"
import { Button } from "@/components/ui/button"
import type { Agent, Entry } from "@/lib/api"
import { toolLabel } from "@/lib/format"
import { useActivity, useAgents } from "@/lib/queries"

const itemClass =
  "flex w-full items-center gap-2.5 rounded-xl px-2 text-left hover:bg-selected focus-visible:outline-2 focus-visible:outline-ring aria-[current=page]:bg-selected"

export function Sidebar({ onSearch }: { onSearch: () => void }) {
  const agents = useAgents()
  const activity = useActivity()
  return (
    <nav
      aria-label="Agents and pages"
      className="flex h-full flex-col gap-4.5 overflow-y-auto px-3 py-4"
    >
      <strong className="px-2 pt-1 text-[17px] font-semibold">Agent Hub</strong>
      <button
        type="button"
        onClick={onSearch}
        className="flex min-h-11 items-center gap-2.5 rounded-xl bg-card px-3.5 text-muted-foreground hover:bg-muted focus-visible:outline-2 focus-visible:outline-ring"
      >
        <SearchIcon className="size-4" />
        <span className="flex-1 text-left">Search</span>
        <kbd className="font-sans text-[13px]">⌘K</kbd>
      </button>
      <div className="flex flex-col">
        <div className="flex items-center">
          <h2 className="flex-1 pl-2 text-sm font-semibold text-muted-foreground">
            Agents
          </h2>
          <Button asChild variant="ghost" size="icon">
            <Link to="/agents/new" aria-label="New agent">
              <PlusIcon />
            </Link>
          </Button>
        </div>
        {agents.data?.map((agent) => (
          <NavLink
            key={agent.name}
            to={`/agents/${agent.name}`}
            className={`${itemClass} min-h-12 py-1.5`}
          >
            <Avatar {...agent} />
            <span className="min-w-0 flex-1">
              <span className="block truncate font-semibold">{agent.name}</span>
              <span className="block truncate text-[13px] text-muted-foreground">
                {currentLine(agent, activity.data)}
              </span>
            </span>
          </NavLink>
        ))}
        {agents.error && (
          <p role="alert" className="px-2 text-[13px] text-destructive">
            {agents.error.message}
          </p>
        )}
        {agents.data?.length === 0 && (
          <p className="px-2 text-[13px] text-muted-foreground">No agents yet.</p>
        )}
      </div>
      <div className="mt-auto flex flex-col">
        <PageLink to="/activity">Activity</PageLink>
        <PageLink to="/library">Library</PageLink>
        <PageLink to="/settings">Settings</PageLink>
      </div>
    </nav>
  )
}

function PageLink({ to, children }: { to: string; children: ReactNode }) {
  return (
    <NavLink to={to} className={`${itemClass} min-h-11`}>
      {children}
    </NavLink>
  )
}

/** What the agent is doing now, or its role when it is idle. */
function currentLine(agent: Agent, activity: Entry[] = []) {
  if (agent.status !== "busy") return agent.role
  const latest = activity.find(
    (entry) => entry.agent === agent.name && entry.kind !== "user"
  )
  return latest?.kind === "tool" ? toolLabel(latest.body) : "Working…"
}
