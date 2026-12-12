import type { ToolCall } from "@/lib/api"

const verbs: Record<string, string> = {
  read: "Read",
  write: "Wrote",
  edit: "Edited",
  patch: "Edited",
  shell: "Ran",
  glob: "Looked for",
  grep: "Searched for",
  webfetch: "Opened",
  websearch: "Searched the web for",
  skill: "Used skill",
  subagent: "Delegated",
}

/** Says what a tool call did, such as "Edited src/main.rs". */
export function toolLabel({ name, input }: ToolCall) {
  const subject = ["command", "path", "pattern", "query", "url", "id", "description"]
    .map((key) => input?.[key])
    .find((value) => typeof value === "string")
  const verb = verbs[name]
  if (!verb) return `Used ${name}`
  return typeof subject === "string" ? `${verb} ${firstLine(subject)}` : verb
}

export function firstLine(text: string) {
  return text.trim().split("\n", 1)[0] ?? ""
}

/** The first line of a Markdown reply, without the formatting marks. */
export function plainFirstLine(markdown: string) {
  return firstLine(markdown).replace(/^#+ |\*\*|`/g, "")
}

const time = new Intl.DateTimeFormat(undefined, { timeStyle: "short" })
const dayAndTime = new Intl.DateTimeFormat(undefined, {
  dateStyle: "medium",
  timeStyle: "short",
})

export function formatTime(milliseconds: number) {
  const date = new Date(milliseconds)
  const today = date.toDateString() === new Date().toDateString()
  return (today ? time : dayAndTime).format(date)
}
