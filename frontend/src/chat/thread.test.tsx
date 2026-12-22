import { describe, expect, it } from "vitest"
import { screen } from "@testing-library/react"
import type { Agent, Entry } from "@/lib/api"
import { renderPage } from "@/test/render"
import { Thread } from "./thread"

const sam = { name: "sam", color: "sky", status: "busy" } as Agent
const asked = {
  id: 1,
  agent: "sam",
  turn: 3,
  created_at: 0,
  kind: "user",
  body: "Write a haiku",
} as Entry

describe("Thread", () => {
  it("shows the reply as it is written", () => {
    renderPage(
      <Thread agent={sam} entries={[asked]} draft={{ turn: 3, text: "Autumn wind" }} />
    )
    expect(screen.getByText("Autumn wind")).toBeTruthy()
    expect(screen.queryByText("Working…")).toBeNull()
  })

  it("says it is working until the first piece arrives", () => {
    renderPage(<Thread agent={sam} entries={[asked]} draft={null} />)
    expect(screen.getByText("Working…")).toBeTruthy()
  })

  it("ignores a draft from another turn", () => {
    renderPage(
      <Thread agent={sam} entries={[asked]} draft={{ turn: 2, text: "old" }} />
    )
    expect(screen.queryByText("old")).toBeNull()
  })
})
