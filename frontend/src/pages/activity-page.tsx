import { useState } from "react"
import { cn } from "cn"
import { Link } from "react-router"
import { Avatar } from "@/agents/avatar"
import { Chip, Notice, PageBody, PageHeader } from "@/layout/page"
import { panelClass } from "@/layout/shell"
import type { Entry } from "@/lib/api"
import { firstLine, formatTime, isShownElsewhere, plainFirstLine, toolLabel } from "@/lib/format"
import { useActivity, useAgents } from "@/lib/queries"

export function ActivityPage() {
  const agents = useAgents()
  const activity = useActivity()
  const [only, setOnly] = useState<string | null>(null)
  const entries = activity.data?.filter(
    (entry) => isShown(entry) && (!only || entry.agent === only)
  )
  return (
    <main className={panelClass}>
      <PageHeader title="Activity" subtitle="What every agent has been doing" />
      <PageBody>
        <div className="flex flex-col gap-4">
          <div className="flex flex-wrap gap-2">
            <Chip pressed={!only} onClick={() => setOnly(null)}>
              All agents
            </Chip>
            {agents.data?.map(({ name }) => (
              <Chip key={name} pressed={only === name} onClick={() => setOnly(name)}>
                {name}
              </Chip>
            ))}
          </div>
          {activity.error && <Notice error>{activity.error.message}</Notice>}
          {entries?.length === 0 && <Notice>Nothing here yet.</Notice>}
          <ul className="flex flex-col">
            {entries?.map((entry) => (
              <li key={entry.id}>
                <Link
                  to={`/agents/${entry.agent}`}
                  className="flex min-h-14 items-center gap-2.5 rounded-xl px-2 py-1.5 hover:bg-muted focus-visible:outline-2 focus-visible:outline-ring"
                >
                  <Avatar
                    name={entry.agent}
                    color={
                      agents.data?.find(({ name }) => name === entry.agent)?.color
                    }
                  />
                  <span className="min-w-0 flex-1">
                    <span
                      className={cn(
                        "block truncate",
                        isFailure(entry) && "text-destructive"
                      )}
                    >
                      {summary(entry)}
                    </span>
                    <span className="text-[13px] text-muted-foreground">
                      {entry.agent}
                    </span>
                  </span>
                  <time className="shrink-0 text-[13px] text-muted-foreground">
                    {formatTime(entry.created_at)}
                  </time>
                </Link>
              </li>
            ))}
          </ul>
        </div>
      </PageBody>
    </main>
  )
}

function isShown(entry: Entry) {
  if (entry.kind === "tool") return !isShownElsewhere(entry.body)
  return entry.kind !== "done"
}

function isFailure(entry: Entry) {
  return entry.kind === "error" || (entry.kind === "tool" && !!entry.body.error)
}

function summary(entry: Entry) {
  switch (entry.kind) {
    case "user":
      return `You: ${firstLine(entry.body)}`
    case "main":
      return `main: ${firstLine(entry.body)}`
    case "agent":
      return plainFirstLine(entry.body)
    case "error":
      return firstLine(entry.body)
    case "tool":
      return toolLabel(entry.body)
    case "ask":
      return `Asked: ${entry.body.text}`
    case "answer":
      return entry.body.approved ? "You confirmed" : "You declined"
    case "action":
      return entry.body
    case "stopped":
      return "Stopped"
    case "done":
      return "Finished"
  }
}
