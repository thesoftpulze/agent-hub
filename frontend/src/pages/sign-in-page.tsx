import { useState } from "react"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Maker } from "@/layout/maker"
import { Notice } from "@/layout/page"
import { useSignIn } from "@/lib/queries"

export function SignInPage() {
  const [password, setPassword] = useState("")
  const signIn = useSignIn()
  return (
    <main className="flex min-h-dvh flex-col items-center justify-center gap-6 p-4 text-[15px]/relaxed">
      <form
        className="flex w-full max-w-90 flex-col gap-5 rounded-[18px] bg-card p-6"
        onSubmit={(event) => {
          event.preventDefault()
          signIn.mutate(password)
        }}
      >
        <h1 className="text-lg/tight font-semibold">Agent Hub</h1>
        <input type="hidden" name="username" autoComplete="username" value="agent-hub" />
        <label className="flex flex-col gap-1.5">
          <span className="font-medium">Password</span>
          <Input
            type="password"
            name="password"
            autoComplete="current-password"
            autoFocus
            required
            value={password}
            onChange={(event) => setPassword(event.target.value)}
            aria-invalid={signIn.isError}
          />
        </label>
        {signIn.error && <Notice error>{signIn.error.message}</Notice>}
        <Button type="submit" disabled={signIn.isPending}>
          {signIn.isPending ? "Signing in…" : "Sign in"}
        </Button>
      </form>
      <Maker />
    </main>
  )
}
