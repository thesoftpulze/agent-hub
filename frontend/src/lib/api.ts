/** `elsewhere`: working on a turn that was started in a terminal. */
export type Status = "idle" | "busy" | "elsewhere" | "error" | "stopped"

export const isWorking = (status: Status) =>
  status === "busy" || status === "elsewhere"

export const colors = ["sky", "coral", "lilac", "moss", "rose", "mint"] as const
export type Color = (typeof colors)[number]

/** The agent with this name manages the others. */
export const mainAgent = "main"

export type AgentInput = {
  role: string
  color: Color
  runtime: string
  provider: string
  model: string
  workspace?: string | null
  skills: string[]
  mcp: string[]
  instructions: string
}

export type Agent = Omit<AgentInput, "instructions"> & {
  name: string
  status: Status
}

export type AgentDetails = Agent & {
  instructions: string
  workspace_dir: string
}

export type ToolCall = {
  name: string
  input: Record<string, unknown> | null
  output: string | null
  diff: string | null
  error: string | null
}

export type Ask = { text: string; detail: string | null }

export type Entry = {
  id: number
  agent: string
  turn: number
  created_at: number
} & (
  | { kind: "user"; body: string }
  | { kind: "main"; body: string }
  | { kind: "agent"; body: string }
  | { kind: "error"; body: string }
  | { kind: "tool"; body: ToolCall }
  | { kind: "ask"; body: Ask }
  | { kind: "answer"; body: { ask: number; approved: boolean } }
  | { kind: "action"; body: string }
  | { kind: "done" | "stopped" }
)

export type Update =
  | ({ type: "entry" } & Entry)
  | { type: "status"; agent: string; status: Status }
  | { type: "turn_ended"; agent: string; turn: number }
  | { type: "delta"; agent: string; turn: number; text: string; first: boolean }
  | { type: "agents_changed" }

/** The part of a reply written so far; the saved reply replaces it. */
export type Draft = { turn: number; text: string } | null

export type Library = {
  skills: { name: string; description: string }[]
  mcp: {
    name: string
    transport: "local" | "remote"
    target: string
    settings: string[]
  }[]
  problems: string[]
  skills_dir: string
  mcp_dir: string
}

export type Runtime = {
  name: string
  info: {
    providers: { id: string; name: string }[]
    models: { provider: string; name: string }[]
  } | null
  error: string | null
}

export type Session = { required: boolean; signed_in: boolean }

export type System = { version: string; home: string; docker: boolean }

export type UpdateStatus = {
  current: string
  latest: string | null
  available: boolean
  docker: boolean
  disabled: boolean
  error: string | null
}

export type Access = "skills" | "mcp"

export class ApiError extends Error {
  readonly status: number

  constructor(status: number, message: string) {
    super(message)
    this.status = status
  }
}

async function request<T>(
  method: string,
  path: string,
  body?: unknown
): Promise<T> {
  const response = await fetch(`/api${path}`, {
    method,
    headers: {
      accept: "application/json",
      ...(body !== undefined && { "content-type": "application/json" }),
    },
    body: body === undefined ? undefined : JSON.stringify(body),
  }).catch(() => {
    throw new Error("Can't reach Agent Hub. Check that it is still running.")
  })
  if (!response.ok) {
    const error = (await response.json().catch(() => null)) as {
      message?: string
    } | null
    throw new ApiError(
      response.status,
      response.status === 429
        ? "Too many attempts. Wait a minute, then try again."
        : (error?.message ?? `The request failed (${response.status}).`)
    )
  }
  return (response.status === 204 ? undefined : await response.json()) as T
}

const agentPath = (name: string) => `/agents/${encodeURIComponent(name)}`

export const api = {
  session: () => request<Session>("GET", "/session"),
  signIn: (password: string) => request<void>("POST", "/session", { password }),
  signOut: () => request<void>("DELETE", "/session"),
  agents: () => request<Agent[]>("GET", "/agents"),
  brokenAgents: () =>
    request<{ name: string; error: string }[]>("GET", "/broken-agents"),
  agent: (name: string) => request<AgentDetails>("GET", agentPath(name)),
  createAgent: (name: string, input: AgentInput) =>
    request<AgentDetails>("POST", "/agents", { name, ...input }),
  updateAgent: (name: string, input: AgentInput) =>
    request<AgentDetails>("PUT", agentPath(name), input),
  deleteAgent: (name: string) => request<void>("DELETE", agentPath(name)),
  history: (name: string, limit: number) =>
    request<Entry[]>("GET", `${agentPath(name)}/history?limit=${limit}`),
  send: (name: string, text: string) =>
    request<{ turn: number }>("POST", `${agentPath(name)}/messages`, { text }),
  cancel: (name: string) => request<void>("POST", `${agentPath(name)}/cancel`),
  restart: (name: string) => request<void>("POST", `${agentPath(name)}/restart`),
  newSession: (name: string) =>
    request<void>("POST", `${agentPath(name)}/new-session`),
  setAccess: (name: string, access: Access, item: string, granted: boolean) =>
    request<void>(
      granted ? "PUT" : "DELETE",
      `${agentPath(name)}/${access}/${encodeURIComponent(item)}`
    ),
  answer: (ask: number, approved: boolean) =>
    request<void>("POST", `/questions/${ask}`, { approved }),
  library: () => request<Library>("GET", "/library"),
  skill: (name: string) =>
    request<{ text: string }>(
      "GET",
      `/library/skills/${encodeURIComponent(name)}`
    ),
  activity: () => request<Entry[]>("GET", "/activity"),
  system: () => request<System>("GET", "/system"),
  runtimes: () => request<Runtime[]>("GET", "/runtimes"),
  update: () => request<UpdateStatus>("GET", "/system/update"),
}
