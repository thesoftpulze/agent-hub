import { useState, type KeyboardEvent } from "react"
import { ArrowUpIcon } from "lucide-react"
import { Button } from "@/components/ui/button"
import type { Agent } from "@/lib/api"
import { useCancel, useSend } from "@/lib/queries"

/** Unsent text, kept while you look at another agent. */
const drafts = new Map<string, string>()

export function Composer({ agent, onSent }: { agent: Agent; onSent: () => void }) {
  const [text, setText] = useState(drafts.get(agent.name) ?? "")
  const send = useSend(agent.name)
  const cancel = useCancel()

  const change = (value: string) => {
    drafts.set(agent.name, value)
    setText(value)
  }
  const submit = () => {
    if (!text.trim() || send.isPending) return
    send.mutate(text, {
      onSuccess: () => {
        change("")
        onSent()
      },
    })
  }
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
      event.preventDefault()
      submit()
    }
  }

  return (
    <form
      className="mx-auto w-full max-w-200 px-2.5 pt-2 pb-3 md:px-6 md:pb-5"
      onSubmit={(event) => {
        event.preventDefault()
        submit()
      }}
    >
      <div className="flex items-end gap-1.5 rounded-[18px] border border-input bg-muted py-1.5 pr-1.5 pl-4.5 focus-within:border-ring">
        <textarea
          aria-label="Message"
          placeholder={`Message ${agent.name}…`}
          value={text}
          onChange={(event) => change(event.target.value)}
          onKeyDown={onKeyDown}
          rows={1}
          className="field-sizing-content max-h-48 min-w-0 flex-1 resize-none bg-transparent py-2.5 text-base/6 outline-none placeholder:text-muted-foreground"
        />
        {agent.status === "busy" && (
          <Button
            type="button"
            variant="outline"
            className="h-11"
            onClick={() => cancel.mutate(agent.name)}
          >
            Stop
          </Button>
        )}
        <Button type="submit" size="icon" className="size-11 rounded-[14px]" aria-label="Send" disabled={!text.trim() || send.isPending}>
          <ArrowUpIcon className="size-4.5" />
        </Button>
      </div>
    </form>
  )
}
