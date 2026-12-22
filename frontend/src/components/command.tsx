import { useState } from "react"
import { CheckIcon, CopyIcon } from "lucide-react"
import { Button } from "@/components/ui/button"

/** A terminal command with a button that copies it. */
export function Command({ text }: { text: string }) {
  const [copied, setCopied] = useState(false)
  return (
    <div className="flex max-w-full items-center gap-1 self-start rounded-lg bg-muted py-1 pr-1 pl-3">
      <code className="min-w-0 font-mono text-sm wrap-anywhere text-foreground">
        {text}
      </code>
      <Button
        variant="ghost"
        size="icon"
        aria-label={copied ? "Copied" : "Copy command"}
        onClick={() =>
          navigator.clipboard?.writeText(text).then(() => {
            setCopied(true)
            setTimeout(() => setCopied(false), 1500)
          })
        }
      >
        {copied ? <CheckIcon /> : <CopyIcon />}
      </Button>
    </div>
  )
}
