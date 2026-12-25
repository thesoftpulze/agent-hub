import type { ReactNode } from "react"
import { PlusIcon, SearchIcon } from "lucide-react"
import { Link, NavLink } from "react-router"
import { Avatar } from "@/agents/avatar"
import { Button } from "@/components/ui/button"
import { isWorking, mainAgent, type Agent, type Entry } from "@/lib/api"
import { isEnding, toolLabel } from "@/lib/format"
import { useActivity, useAgents, useBrokenAgents } from "@/lib/queries"

const itemClass =
  "flex w-full items-center gap-2.5 rounded-xl px-2 text-left hover:bg-selected focus-visible:outline-2 focus-visible:outline-ring aria-[current=page]:bg-selected"

export function Sidebar({ onSearch }: { onSearch: () => void }) {
  const agents = useAgents()
  const activity = useActivity()
  const broken = useBrokenAgents()
  const main = agents.data?.find(({ name }) => name === mainAgent)
  const others = agents.data?.filter(({ name }) => name !== mainAgent)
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
      {main && <AgentLink agent={main} activity={activity.data} />}
      {agents.data && !main && (
        <Link to="/new-agent/main" className={`${itemClass} min-h-12 py-1.5`}>
          <Avatar name={mainAgent} />
          <span className="min-w-0 flex-1">
            <span className="block font-semibold">Set up main</span>
            <span className="block text-[13px] text-muted-foreground">
              An agent that manages the others
            </span>
          </span>
        </Link>
      )}
      <div className="flex flex-col">
        <div className="flex items-center">
          <h2 className="flex-1 pl-2 text-sm font-semibold text-muted-foreground">Agents</h2>
          <Button asChild variant="ghost" size="icon">
            <Link to="/new-agent" aria-label="New agent">
              <PlusIcon />
            </Link>
          </Button>
        </div>
        {others?.map((agent) => (
          <AgentLink key={agent.name} agent={agent} activity={activity.data} />
        ))}
        {agents.error && (
          <p role="alert" className="px-2 text-[13px] text-destructive">
            {agents.error.message}
          </p>
        )}
        {broken.data?.map(({ name, error }) => (
          <p key={name} role="alert" className="px-2 py-1.5 text-[13px]">
            <span className="block font-semibold">{name}</span>
            <span className="line-clamp-8 wrap-anywhere text-destructive" title={error}>{error}</span>
          </p>
        ))}
        {others?.length === 0 && !broken.data?.length && (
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

function AgentLink({ agent, activity }: { agent: Agent; activity?: Entry[] }) {
  return (
    <NavLink to={`/agents/${agent.name}`} className={`${itemClass} min-h-12 py-1.5`}>
      <Avatar {...agent} />
      <span className="min-w-0 flex-1">
        <span className="block truncate font-semibold">{agent.name}</span>
        <span className="block truncate text-[13px] text-muted-foreground">
          {currentLine(agent, activity)}
        </span>
      </span>
    </NavLink>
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
  if (!isWorking(agent.status)) return agent.role
  const entries = activity.filter((entry) => entry.agent === agent.name)
  if (isWaiting(entries)) {
    return agent.status === "busy" ? "Waiting for your answer" : "Waiting in a terminal"
  }
  const latest = entries.find(({ kind }) => kind !== "user" && kind !== "main")
  return latest?.kind === "tool" ? toolLabel(latest.body) : "Working…"
}

function isWaiting(entries: Entry[]) {
  const answered = new Set(
    entries.map((entry) => (entry.kind === "answer" ? entry.body.ask : undefined))
  )
  const ended = new Set(entries.filter(isEnding).map(({ turn }) => turn))
  return entries.some(
    ({ id, turn, kind }) => kind === "ask" && !answered.has(id) && !ended.has(turn)
  )
}
