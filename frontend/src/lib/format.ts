import type { Entry, ToolCall } from "@/lib/api"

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

const hubTools: Record<string, string> = {
  list_agents: "Looked up the agents",
  list_library: "Looked up the library",
  list_models: "Looked up the models",
  show_agent: "Looked at",
  read_chat: "Read the chat of",
  message_agent: "Messaged",
  create_agent: "Create",
  edit_agent: "Edit",
  delete_agent: "Delete",
  grant_access: "Give access to",
  remove_access: "Remove access from",
}

const changingTools = /^agent-hub_(create|edit|delete|grant|remove)_/

/** A change by the main agent already shows as a question or a result. */
export function isShownElsewhere({ name, error }: ToolCall) {
  return changingTools.test(name) && !error
}

/** Says what a tool call did, such as "Edited src/main.rs". */
export function toolLabel({ name, input }: ToolCall) {
  const hubTool = hubTools[name.replace(/^agent-hub_/, "")]
  if (hubTool) return [hubTool, input?.name].filter(Boolean).join(" ")
  const subject = ["command", "path", "file_path", "pattern", "query", "url", "id", "skill", "description"]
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

export function isEnding({ kind }: Entry) {
  return kind === "done" || kind === "error" || kind === "stopped"
}
