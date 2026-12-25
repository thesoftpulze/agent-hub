import { describe, expect, it } from "vitest"
import type { Entry } from "@/lib/api"
import { groupTurns } from "./turns"

let nextId = 1
const entry = (turn: number, fields: Record<string, unknown>) =>
  ({ id: nextId++, agent: "sam", turn, created_at: 0, ...fields }) as Entry

describe("groupTurns", () => {
  it("puts each message with its replies", () => {
    const turns = groupTurns(
      [
        entry(1, { kind: "user", body: "hi" }),
        entry(1, { kind: "agent", body: "hello" }),
        entry(1, { kind: "done" }),
        entry(2, { kind: "user", body: "again" }),
        entry(2, { kind: "agent", body: "sure" }),
        entry(2, { kind: "done" }),
      ],
      false
    )
    expect(turns.map(({ id }) => id)).toEqual([1, 2])
    expect(turns[0]?.message?.body).toBe("hi")
    expect(turns[0]?.replies.map(({ kind }) => kind)).toEqual(["agent", "done"])
    expect(turns.every(({ state }) => state === "ended")).toBe(true)
  })

  it("marks the first open turn running and later ones waiting", () => {
    const turns = groupTurns(
      [
        entry(1, { kind: "user", body: "first" }),
        entry(1, { kind: "done" }),
        entry(2, { kind: "user", body: "second" }),
        entry(2, { kind: "agent", body: "working on it" }),
        entry(3, { kind: "user", body: "third" }),
      ],
      true
    )
    expect(turns.map(({ state }) => state)).toEqual([
      "ended",
      "running",
      "waiting",
    ])
  })

  it("treats an error or a stop as the end of a turn", () => {
    const turns = groupTurns(
      [
        entry(1, { kind: "user", body: "a" }),
        entry(1, { kind: "error", body: "failed" }),
        entry(2, { kind: "user", body: "b" }),
        entry(2, { kind: "stopped" }),
        entry(3, { kind: "user", body: "c" }),
      ],
      true
    )
    expect(turns.map(({ state }) => state)).toEqual([
      "ended",
      "ended",
      "running",
    ])
  })

  it("leaves every turn ended while the agent is idle", () => {
    const turns = groupTurns([entry(1, { kind: "user", body: "a" })], false)
    expect(turns[0]?.state).toBe("ended")
  })
})
