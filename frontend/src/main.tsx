import { StrictMode } from "react"
import {
  MutationCache,
  QueryClient,
  QueryClientProvider,
} from "@tanstack/react-query"
import { ThemeProvider } from "next-themes"
import { createRoot } from "react-dom/client"
import { BrowserRouter } from "react-router"
import { toast } from "sonner"
import { App } from "@/app"
import { Toaster } from "@/components/ui/sonner"
import "@/index.css"

const client = new QueryClient({
  defaultOptions: { queries: { retry: 1 } },
  mutationCache: new MutationCache({
    onError: (error) => toast.error(error.message),
  }),
})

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
