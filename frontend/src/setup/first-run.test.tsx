import { describe, expect, it } from "vitest"
import { screen } from "@testing-library/react"
import { fakeApi, renderPage } from "@/test/render"
import { FirstRun } from "./first-run"

const opencodeReady = {
  name: "opencode",
  info: { providers: [{ id: "go", name: "OpenCode Go" }], models: [] },
  error: null,
}
const opencodeSignedOut = {
  name: "opencode",
  info: { providers: [], models: [] },
  error: null,
}
const claudeMissing = {
  name: "claude-code",
  info: null,
  error: "claude failed: not found",
}

describe("FirstRun", () => {
  it("shows what is ready and the Docker command for what is missing", async () => {
    fakeApi({
      "/runtimes": [opencodeReady, claudeMissing],
      "/system": { version: "0.1.1", home: "/home/node", docker: true },
    })
    renderPage(<FirstRun />)

    expect(await screen.findByText("Signed in to OpenCode Go.")).toBeTruthy()
    expect(
      await screen.findByText("docker compose exec hub install-claude-code")
    ).toBeTruthy()
    expect(screen.getByRole("link", { name: "New agent" })).toBeTruthy()
  })

  it("gives the sign-in command without the Docker prefix outside a container", async () => {
    fakeApi({
      "/runtimes": [opencodeSignedOut],
      "/system": { version: "0.1.1", home: "/home/me", docker: false },
    })
    renderPage(<FirstRun />)

    expect(await screen.findByText("opencode auth login")).toBeTruthy()
    expect(
      screen.getByText(/it can only answer once a runtime is ready/)
    ).toBeTruthy()
  })
})
