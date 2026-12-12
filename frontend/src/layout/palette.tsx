import { useNavigate } from "react-router"
import {
  Command,
  CommandDialog,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/components/ui/command"
import { useAgents } from "@/lib/queries"

const pages = [
  { name: "New agent", path: "/agents/new" },
  { name: "Activity", path: "/activity" },
  { name: "Library", path: "/library" },
  { name: "Settings", path: "/settings" },
]

export function Palette({
  open,
  onOpenChange,
}: {
  open: boolean
  onOpenChange: (open: boolean) => void
}) {
  const navigate = useNavigate()
  const agents = useAgents()
  const goTo = (path: string) => {
    onOpenChange(false)
    void navigate(path)
  }
  return (
    <CommandDialog
      open={open}
      onOpenChange={onOpenChange}
      title="Search"
      description="Go to an agent or a page"
    >
      <Command>
        <CommandInput placeholder="Agent or page" />
        <CommandList>
          <CommandEmpty>No match. Try an agent's name.</CommandEmpty>
          <CommandGroup heading="Agents">
            {agents.data?.map(({ name, role }) => (
              <CommandItem
                key={name}
                value={`${name} ${role}`}
                className="min-h-10"
                onSelect={() => goTo(`/agents/${name}`)}
              >
                {name}
                <span className="truncate text-muted-foreground">{role}</span>
              </CommandItem>
            ))}
          </CommandGroup>
          <CommandGroup heading="Pages">
            {pages.map(({ name, path }) => (
              <CommandItem
                key={path}
                className="min-h-10"
                onSelect={() => goTo(path)}
              >
                {name}
              </CommandItem>
            ))}
          </CommandGroup>
        </CommandList>
      </Command>
    </CommandDialog>
  )
}
