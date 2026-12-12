import type { Entry } from "@/lib/api"
import { isEnding } from "@/lib/format"

export type TurnState = "running" | "waiting" | "ended"

export type Turn = {
  id: number
  message?: Entry & { kind: "user" | "main" }
  replies: Entry[]
  state: TurnState
}

/** Groups history, which is sorted by turn, into turns. */
export function groupTurns(entries: Entry[], busy: boolean): Turn[] {
  const turns: Turn[] = []
  for (const entry of entries) {
    let turn = turns.at(-1)
    if (turn?.id !== entry.turn) {
      turn = { id: entry.turn, replies: [], state: "ended" }
      turns.push(turn)
    }
    if (entry.kind === "user" || entry.kind === "main") {
      turn.message = entry
    } else {
      turn.replies.push(entry)
    }
  }
  if (busy) {
    const open = turns.slice(turns.findLastIndex(hasEnded) + 1)
    for (const [index, turn] of open.entries()) {
      turn.state = index === 0 ? "running" : "waiting"
    }
  }
  return turns
}

function hasEnded({ replies }: Turn) {
  return replies.some(isEnding)
}
