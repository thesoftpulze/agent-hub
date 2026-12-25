import { memo } from "react"
import { CheckIcon } from "lucide-react"
import { Avatar } from "@/agents/avatar"
import { Markdown } from "@/chat/markdown"
import { Question, type QuestionState } from "@/chat/question"
import { ToolLine } from "@/chat/tool-line"
import { groupTurns, type Turn } from "@/chat/turns"
import { isWorking, type Agent, type Draft, type Entry } from "@/lib/api"
import { formatTime, isShownElsewhere } from "@/lib/format"

export function Thread({
  agent,
  entries,
  draft = null,
}: {
  agent: Agent
  entries: Entry[]
  draft?: Draft
}) {
  return groupTurns(entries, isWorking(agent.status)).map((turn) => (
    <TurnView
      key={turn.id}
      turn={turn}
      agent={agent}
      draft={draft?.turn === turn.id ? draft.text : ""}
    />
  ))
}

function TurnView({ turn, agent, draft }: { turn: Turn; agent: Agent; draft: string }) {
  const { message, replies, state } = turn
  const started = replies[0] ?? message
  const answerTo = (ask: number): QuestionState => {
    const answer = replies.find((entry) => entry.kind === "answer" && entry.body.ask === ask)
    if (answer?.kind === "answer") return answer.body.approved ? "confirmed" : "declined"
    if (state !== "running") return "unanswered"
    return agent.status === "elsewhere" ? "elsewhere" : "waiting"
  }
  const waiting = replies.some(({ kind, id }) => kind === "ask" && ["waiting", "elsewhere"].includes(answerTo(id)))
  return (
    <>
      {message && (
        <div className="flex max-w-[min(560px,86%)] flex-col items-end gap-1 self-end">
          {message.kind === "main" && (
            <span className="text-[13px] text-muted-foreground">From main</span>
          )}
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
                <time className="text-[13px] text-muted-foreground">
                  {formatTime(started.created_at)}
                </time>
              )}
            </div>
            {replies.map((entry) =>
              entry.kind === "ask" ? (
                <Question
                  key={entry.id}
                  id={entry.id}
                  ask={entry.body}
                  answer={answerTo(entry.id)}
                />
              ) : (
                <Reply key={entry.id} entry={entry} />
              )
            )}
            {state === "running" && draft && <Markdown>{draft}</Markdown>}
            {state === "running" && !waiting && !draft && (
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
      return isShownElsewhere(entry.body) ? null : <ToolLine call={entry.body} />
    case "action":
      return (
        <p className="flex items-center gap-2.5 rounded-[14px] bg-muted px-4 py-2.5">
          <CheckIcon className="size-4 shrink-0 text-success" />
          {entry.body}
        </p>
      )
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
