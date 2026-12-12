import { memo } from "react"
import { Avatar } from "@/agents/avatar"
import { Markdown } from "@/chat/markdown"
import { ToolLine } from "@/chat/tool-line"
import { groupTurns, type Turn } from "@/chat/turns"
import type { Agent, Entry } from "@/lib/api"
import { formatTime } from "@/lib/format"

export function Thread({ agent, entries }: { agent: Agent; entries: Entry[] }) {
  return groupTurns(entries, agent.status === "busy").map((turn) => (
    <TurnView key={turn.id} turn={turn} agent={agent} />
  ))
}

function TurnView({ turn, agent }: { turn: Turn; agent: Agent }) {
  const { message, replies, state } = turn
  const started = replies[0] ?? message
  return (
    <>
      {message && (
        <div className="flex max-w-[min(560px,86%)] flex-col items-end gap-1 self-end">
          <p className="rounded-[18px] rounded-br-md bg-muted px-4 py-2.5 wrap-anywhere whitespace-pre-wrap">
            {message.body}
          </p>
          {state === "waiting" && (
            <span className="text-[13px] text-muted-foreground">Waiting for {agent.name}</span>
          )}
        </div>
      )}
      {(replies.length > 0 || state === "running") && (
        <article className="flex gap-3.5">
          <Avatar name={agent.name} color={agent.color} />
          <div className="flex min-w-0 flex-1 flex-col gap-2">
            <div className="flex items-baseline gap-2">
              <strong className="font-semibold">{agent.name}</strong>
              {started && (
                <time className="text-[13px] text-muted-foreground">{formatTime(started.created_at)}</time>
              )}
            </div>
            {replies.map((entry) => (
              <Reply key={entry.id} entry={entry} />
            ))}
            {state === "running" && (
              <p role="status" className="text-muted-foreground motion-safe:animate-pulse">
                Working…
              </p>
            )}
          </div>
        </article>
      )}
    </>
  )
}

const Reply = memo(function Reply({ entry }: { entry: Entry }) {
  switch (entry.kind) {
    case "agent":
      return <Markdown>{entry.body}</Markdown>
    case "tool":
      return <ToolLine call={entry.body} />
    case "error":
      return (
        <div className="rounded-[14px] bg-muted px-4.5 py-4">
          <strong className="font-semibold text-destructive">This turn failed</strong>
          <p className="wrap-anywhere whitespace-pre-wrap">{entry.body}</p>
        </div>
      )
    case "stopped":
      return <p className="text-muted-foreground">Stopped</p>
    default:
      return null
  }
})
