import { useEffect, useState } from "react"
import { Outlet, useLocation } from "react-router"
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetTitle,
} from "@/components/ui/sheet"
import { Palette } from "@/layout/palette"
import type { ShellContext } from "@/layout/page"
import { Sidebar } from "@/layout/sidebar"
import { useLiveUpdates } from "@/lib/live-updates"

export function Shell() {
  const connected = useLiveUpdates()
  const { pathname } = useLocation()
  const [paletteOpen, setPaletteOpen] = useState(false)
  const [sidebarPath, setSidebarPath] = useState<string | null>(null)

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "k" && (event.metaKey || event.ctrlKey)) {
        event.preventDefault()
        setPaletteOpen((open) => !open)
      }
    }
    window.addEventListener("keydown", onKeyDown)
    return () => window.removeEventListener("keydown", onKeyDown)
  }, [])

  const openPalette = () => {
    setSidebarPath(null)
    setPaletteOpen(true)
  }
  const context: ShellContext = { openSidebar: () => setSidebarPath(pathname) }

  return (
    <div className="flex h-dvh overflow-hidden text-[15px]/relaxed">
      <div className="hidden w-66 shrink-0 md:block">
        <Sidebar onSearch={openPalette} />
      </div>
      <Sheet
        open={sidebarPath === pathname}
        onOpenChange={(open) => setSidebarPath(open ? pathname : null)}
      >
        <SheetContent side="left" className="w-72 gap-0 bg-background">
          <SheetTitle className="sr-only">Menu</SheetTitle>
          <SheetDescription className="sr-only">Agents and pages</SheetDescription>
          <Sidebar onSearch={openPalette} />
        </SheetContent>
      </Sheet>
      <div className="flex min-w-0 flex-1 flex-col">
        {!connected && (
          <p role="status" className="px-6 pt-2 text-center text-[13px] text-destructive">
            Lost the connection to Agent Hub. Trying again…
          </p>
        )}
        <Outlet context={context} />
      </div>
      <Palette open={paletteOpen} onOpenChange={setPaletteOpen} />
    </div>
  )
}

export const panelClass =
  "flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden bg-card md:m-2.5 md:rounded-[18px]"
