import { describe, expect, it } from "vitest"
import { screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { fakeApi, renderPage } from "@/test/render"
import { Question } from "./question"

const ask = { text: "Delete the agent qa?", detail: null }

describe("Question", () => {
  it("sends the answer when confirmed", async () => {
    const fetch = fakeApi({ "/questions/7": undefined })
    renderPage(<Question id={7} ask={ask} answer="waiting" />)

    await userEvent.click(screen.getByRole("button", { name: "Confirm" }))

    await waitFor(() => expect(fetch).toHaveBeenCalledOnce())
    const [url, init] = fetch.mock.calls[0]!
    expect(url).toBe("/api/questions/7")
    expect(init?.method).toBe("POST")
    expect(JSON.parse(String(init?.body))).toEqual({ approved: true })
  })

  it("shows the outcome instead of buttons once answered", () => {
    renderPage(<Question id={7} ask={ask} answer="unanswered" />)
    expect(screen.queryByRole("button")).toBeNull()
    expect(
      screen.getByText("Not answered, so nothing was changed")
    ).toBeTruthy()
  })
})
