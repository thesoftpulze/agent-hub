import type { ReactNode } from "react"
import { MenuIcon } from "lucide-react"
import { useOutletContext } from "react-router"
import { Button } from "@/components/ui/button"

export type ShellContext = { openSidebar: () => void }

export function PageHeader({
  title,
  subtitle,
  children,
}: {
  title: string
  subtitle?: string
  children?: ReactNode
}) {
  const { openSidebar } = useOutletContext<ShellContext>()
  return (
    <header className="flex min-h-16 items-center gap-3 px-2.5 pt-3 pb-2 md:pr-3 md:pl-6">
      <Button
        variant="ghost"
        size="icon"
        className="md:hidden"
        aria-label="Open menu"
        onClick={openSidebar}
      >
        <MenuIcon />
      </Button>
      <div className="min-w-0 flex-1">
        <h1 className="truncate text-lg/tight font-semibold">{title}</h1>
        {subtitle && (
          <p className="truncate text-[13px] text-muted-foreground">{subtitle}</p>
        )}
      </div>
      {children}
    </header>
  )
}

export function PageBody({ children }: { children: ReactNode }) {
  return (
    <div className="relative min-h-0 flex-1 overflow-y-auto">
      <div className="flex max-w-215 flex-col gap-9 px-4 pt-4 pb-14 md:px-6">
        {children}
      </div>
    </div>
  )
}

export function Section({
  title,
  children,
}: {
  title: string
  children: ReactNode
}) {
  return (
    <section className="flex flex-col gap-4">
      <h2 className="text-[17px] font-semibold">{title}</h2>
      {children}
    </section>
  )
}

export function Notice({
  children,
  error,
}: {
  children: ReactNode
  error?: boolean
}) {
  return (
    <p
      role={error ? "alert" : undefined}
      className={error ? "text-destructive" : "text-muted-foreground"}
    >
      {children}
    </p>
  )
}

export function Chip({
  pressed,
  onClick,
  children,
}: {
  pressed: boolean
  onClick: () => void
  children: ReactNode
}) {
  return (
    <button
      type="button"
      aria-pressed={pressed}
      onClick={onClick}
      className="min-h-9 rounded-full border px-3 hover:bg-muted focus-visible:outline-2 focus-visible:outline-ring aria-pressed:border-foreground aria-pressed:bg-foreground aria-pressed:text-card pointer-coarse:min-h-11 pointer-coarse:px-4"
    >
      {children}
    </button>
  )
}
