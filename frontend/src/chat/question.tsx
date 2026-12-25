import { Button } from "@/components/ui/button"
import type { Ask } from "@/lib/api"
import { useAnswer } from "@/lib/queries"

export type QuestionState = "waiting" | "elsewhere" | "confirmed" | "declined" | "unanswered"

const outcomes = {
  elsewhere: "Answer this in the terminal where you asked",
  confirmed: "Confirmed",
  declined: "Declined",
  unanswered: "Not answered, so nothing was changed",
}

/** The main agent can't continue until this is answered. */
export function Question({ id, ask, answer }: { id: number; ask: Ask; answer: QuestionState }) {
  const send = useAnswer()
  return (
    <div className="flex flex-col gap-3 rounded-[14px] bg-muted px-4.5 py-4">
      <p className="font-medium wrap-anywhere">{ask.text}</p>
      {ask.detail && (
        <pre className="max-h-72 overflow-auto rounded-xl bg-background p-3.5 font-mono text-[13px]/relaxed whitespace-pre-wrap">
          {ask.detail}
        </pre>
      )}
      {answer === "waiting" ? (
        <div className="flex gap-2.5">
          <Button disabled={send.isPending} onClick={() => send.mutate({ ask: id, approved: true })}>
            Confirm
          </Button>
          <Button
            variant="outline"
            disabled={send.isPending}
            onClick={() => send.mutate({ ask: id, approved: false })}
          >
            Cancel
          </Button>
        </div>
      ) : (
        <p className="text-[13px] text-muted-foreground">{outcomes[answer]}</p>
      )}
    </div>
  )
}
