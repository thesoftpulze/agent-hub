import { useState } from "react"
import { cn } from "cn"
import { ChevronRightIcon } from "lucide-react"
import type { ToolCall } from "@/lib/api"
import { toolLabel } from "@/lib/format"

export function ToolLine({ call }: { call: ToolCall }) {
  const [open, setOpen] = useState(false)
  const lines = detailLines(call)
  return (
    <div className="overflow-hidden rounded-xl bg-muted">
      <button
        type="button"
        aria-expanded={open}
        onClick={() => setOpen(!open)}
        className="flex min-h-10 w-full items-center gap-2 px-3 py-1.5 text-left hover:bg-border focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring pointer-coarse:min-h-11"
      >
        <ChevronRightIcon className={cn("size-3.5 shrink-0 transition-transform", open && "rotate-90")} />
        <span className="min-w-0 flex-1 truncate">{toolLabel(call)}</span>
        {call.error && <span className="text-[13px] text-destructive">Failed</span>}
      </button>
      {open && (
        <div className="mx-1 mb-1 max-h-96 overflow-auto rounded-lg bg-background py-2.5 font-mono text-[13px]/relaxed">
          <div className="w-max min-w-full">
            {lines.map((line, index) => (
              <div
                key={index}
                className={cn(
                  "px-3 whitespace-pre",
                  line.kind === "added" && "bg-added text-added-foreground",
                  line.kind === "removed" && "bg-removed text-removed-foreground",
                  line.kind === "error" && "text-destructive"
                )}
              >
                {line.text || " "}
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  )
}

type Line = { kind: "plain" | "added" | "removed" | "error"; text: string }

function detailLines({ name, input, output, diff, error }: ToolCall): Line[] {
  if (error) return toLines(error, "error")
  if (diff) return diffLines(diff)
  if (name === "write" && typeof input?.content === "string") {
    return toLines(input.content, "added", "+")
  }
  const request =
    typeof input?.command === "string" ? `$ ${input.command}` : JSON.stringify(input, null, 2)
  return [...toLines(request, "plain"), ...toLines(output ?? "", "plain")]
}

function toLines(text: string, kind: Line["kind"], prefix = ""): Line[] {
  return text
    .replace(/\n$/, "")
    .split("\n")
    .map((line) => ({ kind, text: prefix + line }))
}

/** Drops the file headers, which repeat the path already shown in the label. */
function diffLines(diff: string): Line[] {
  return toLines(diff, "plain")
    .filter(({ text }) => !/^(Index: |=+$|--- |\+\+\+ )/.test(text))
    .map(({ text }) => ({
      text,
      kind: text.startsWith("+") ? "added" : text.startsWith("-") ? "removed" : "plain",
    }))
}
