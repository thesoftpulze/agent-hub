import type { ReactNode } from "react"
import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import { render } from "@testing-library/react"
import { MemoryRouter } from "react-router"
import { vi } from "vitest"

/** Renders with fresh query data and a router, as the app does. */
export function renderPage(page: ReactNode) {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return render(
    <QueryClientProvider client={client}>
      <MemoryRouter>{page}</MemoryRouter>
    </QueryClientProvider>
  )
}

/** Answers `fetch` by API path; anything else fails the test. */
export function fakeApi(routes: Record<string, unknown>) {
  return vi
    .spyOn(globalThis, "fetch")
    .mockImplementation(async (input: RequestInfo | URL) => {
      const path = String(input).replace(/^\/api/, "")
      if (!(path in routes)) throw new Error(`unexpected request to ${path}`)
      const body = routes[path]
      return new Response(body === undefined ? null : JSON.stringify(body), {
        status: body === undefined ? 204 : 200,
        headers: { "content-type": "application/json" },
      })
    })
}
