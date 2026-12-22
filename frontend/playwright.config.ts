import { defineConfig, devices } from "@playwright/test"

const port = 8123

/** Runs the browser test against the built `agent-hub` binary, with the UI embedded. */
export default defineConfig({
  testDir: "e2e",
  forbidOnly: Boolean(process.env.CI),
  // One hub serves both projects; each test leaves it empty for the next.
  workers: 1,
  reporter: process.env.CI ? [["list"], ["html", { open: "never" }]] : "list",
  use: { baseURL: `http://127.0.0.1:${port}`, trace: "retain-on-failure" },
  projects: [
    { name: "desktop", use: { ...devices["Desktop Chrome"] } },
    { name: "phone", use: { ...devices["Pixel 7"] } },
  ],
  webServer: {
    command: "sh e2e/start-hub.sh",
    env: { PORT: String(port) },
    url: `http://127.0.0.1:${port}/api/session`,
    reuseExistingServer: false,
  },
})
