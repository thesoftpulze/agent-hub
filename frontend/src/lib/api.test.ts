import { describe, expect, it, vi } from "vitest"
import { api, ApiError } from "@/lib/api"

function respond(status: number, body?: unknown) {
  vi.spyOn(globalThis, "fetch").mockResolvedValue(
    new Response(body === undefined ? null : JSON.stringify(body), {
      status,
      headers: { "content-type": "application/json" },
    })
  )
}

describe("api", () => {
  it("returns the parsed body", async () => {
    respond(200, [{ name: "sam" }])
    await expect(api.agents()).resolves.toEqual([{ name: "sam" }])
  })

  it("passes on the server's explanation", async () => {
    respond(422, { message: "The name is taken." })
    const error = await api.agents().catch((error: unknown) => error)
    expect(error).toBeInstanceOf(ApiError)
    expect((error as ApiError).message).toBe("The name is taken.")
    expect((error as ApiError).status).toBe(422)
  })

  it("explains too many sign-in attempts", async () => {
    respond(429, { message: "Too Many Attempts." })
    await expect(api.signIn("wrong")).rejects.toThrow(
      "Too many attempts. Wait a minute, then try again."
    )
  })

  it("names the status when the server gives no reason", async () => {
    respond(500)
    await expect(api.agents()).rejects.toThrow("The request failed (500).")
  })
})
