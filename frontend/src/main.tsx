import { StrictMode } from "react"
import {
  MutationCache,
  QueryCache,
  QueryClient,
  QueryClientProvider,
} from "@tanstack/react-query"
import { ThemeProvider } from "next-themes"
import { createRoot } from "react-dom/client"
import { BrowserRouter } from "react-router"
import { toast } from "sonner"
import { App } from "@/app"
import { Toaster } from "@/components/ui/sonner"
import { ApiError } from "@/lib/api"
import { keys } from "@/lib/queries"
import "@/index.css"

const client: QueryClient = new QueryClient({
  defaultOptions: { queries: { retry: 1 } },
  queryCache: new QueryCache({ onError: checkSession }),
  mutationCache: new MutationCache({
    onError: (error, _variables, _result, mutation) => {
      checkSession(error)
      if (!mutation.meta?.showsError) toast.error(error.message)
    },
  }),
})

function checkSession(error: Error) {
  if (error instanceof ApiError && error.status === 401) {
    void client.invalidateQueries({ queryKey: keys.session })
  }
}

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <ThemeProvider attribute="class" defaultTheme="dark" enableSystem={false}>
      <QueryClientProvider client={client}>
        <BrowserRouter>
          <App />
        </BrowserRouter>
        <Toaster position="top-center" />
      </QueryClientProvider>
    </ThemeProvider>
  </StrictMode>
)
