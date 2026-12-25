import { expect, test } from "@playwright/test"

test("a new hub guides you to a first chat", async ({ page, request }, info) => {
  await page.goto("/")
  await expect(
    page.getByRole("heading", { name: "Welcome to Agent Hub" })
  ).toBeVisible()
  await expect(page.getByText("Signed in to OpenCode Go.")).toBeVisible()

  // The form has its own tests; here the agent is made through the API.
  const name = `sam-${info.project.name}`
  const created = await request.post("/api/agents", {
    data: {
      name,
      role: "Backend developer",
      color: "moss",
      runtime: "opencode",
      provider: "opencode-go",
      model: "glm",
      workspace: null,
      skills: [],
      mcp: [],
      instructions: "Be brief.\n",
    },
  })
  expect(created.ok()).toBe(true)

  await page.goto(`/agents/${name}`)
  const message = page.getByRole("textbox", { name: "Message" })
  await message.fill("hello there")
  await page.getByRole("button", { name: "Send" }).click()
  await expect(page.getByText(/hello there\|/)).toBeVisible()

  await message.fill("hang")
  await page.getByRole("button", { name: "Send" }).click()
  await page.getByRole("button", { name: "Stop" }).click()
  await expect(page.getByText("Stopped")).toBeVisible()

  const deleted = await request.delete(`/api/agents/${name}`)
  expect(deleted.ok()).toBe(true)
})
