import { describe, expect, it, vi } from "vitest"
import { QueryClient } from "@tanstack/react-query"
import type { Agent, Draft, Entry } from "@/lib/api"
import { apply } from "@/lib/live-updates"
import { keys } from "@/lib/queries"

const sam = { name: "sam", status: "idle" } as Agent
const message = (id: number, turn: number) =>
  ({ id, agent: "sam", turn, created_at: 0, kind: "user", body: `m${id}` }) as Entry

describe("live updates", () => {
  it("adds a new entry to the chat in order, once", () => {
    const client = new QueryClient()
    const historyKey = [...keys.history("sam"), 200]
    client.setQueryData(historyKey, [message(1, 1), message(3, 2)])
    client.setQueryData(keys.activity, [message(3, 2), message(1, 1)])

    apply(client, { type: "entry", ...message(2, 1) })
    apply(client, { type: "entry", ...message(2, 1) })

    const history = client.getQueryData<Entry[]>(historyKey)
    expect(history?.map(({ id }) => id)).toEqual([1, 2, 3])
    const activity = client.getQueryData<Entry[]>(keys.activity)
    expect(activity?.map(({ id }) => id)).toEqual([2, 3, 1])
  })

  it("leaves the cache alone while a reload is under way", () => {
    const client = new QueryClient()
    const historyKey = [...keys.history("sam"), 200]
    client.setQueryData(historyKey, [message(1, 1)])
    vi.spyOn(client, "isFetching").mockReturnValue(1)
    const invalidate = vi.spyOn(client, "invalidateQueries")

    apply(client, { type: "entry", ...message(2, 1) })

    expect(client.getQueryData<Entry[]>(historyKey)).toHaveLength(1)
    expect(invalidate).toHaveBeenCalled()
  })

  it("updates an agent's status in the list and its details", () => {
    const client = new QueryClient()
    client.setQueryData(keys.agents, [sam])
    client.setQueryData(keys.agent("sam"), { ...sam, instructions: "" })

    apply(client, { type: "status", agent: "sam", status: "busy" })

    expect(client.getQueryData<Agent[]>(keys.agents)?.[0]?.status).toBe("busy")
    expect(client.getQueryData<Agent>(keys.agent("sam"))?.status).toBe("busy")
  })

  it("reloads the agents when the main agent changes them", () => {
    const client = new QueryClient()
    const invalidate = vi.spyOn(client, "invalidateQueries")

    apply(client, { type: "agents_changed" })

    expect(invalidate).toHaveBeenCalledWith({ queryKey: keys.agents })
  })

  it("builds a draft from pieces of a reply until the reply is saved", () => {
    const client = new QueryClient()
    const delta = (turn: number, text: string, first = false) =>
      apply(client, { type: "delta", agent: "sam", turn, text, first })

    delta(4, "Hel", true)
    delta(4, "lo")
    expect(client.getQueryData<Draft>(keys.draft("sam"))).toEqual({
      turn: 4,
      text: "Hello",
    })

    delta(5, "New", true)
    expect(client.getQueryData<Draft>(keys.draft("sam"))?.text).toBe("New")

    apply(client, {
      type: "entry",
      id: 9,
      agent: "sam",
      turn: 5,
      created_at: 0,
      kind: "agent",
      body: "New reply",
    })
    expect(client.getQueryData<Draft>(keys.draft("sam"))).toBeNull()
  })

  it("shows no draft when the start of the reply was missed", () => {
    const client = new QueryClient()
    const delta = (text: string, first: boolean) =>
      apply(client, { type: "delta", agent: "sam", turn: 4, text, first })

    delta("ld, how are you", false)
    expect(client.getQueryData<Draft>(keys.draft("sam")) ?? null).toBeNull()

    delta("Next reply", true)
    expect(client.getQueryData<Draft>(keys.draft("sam"))?.text).toBe("Next reply")
  })
})
