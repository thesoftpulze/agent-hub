import { useState } from "react"
import { Chip, Notice, PageBody, PageHeader } from "@/layout/page"
import { panelClass } from "@/layout/shell"
import { Button } from "@/components/ui/button"
import { Checkbox } from "@/components/ui/checkbox"
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog"
import { mainAgent, type Access, type Agent, type Library } from "@/lib/api"
import { useAgents, useLibrary, useSetAccess, useSkill } from "@/lib/queries"

const tabs = { skills: "Skills", mcp: "MCP servers", access: "Access" }
type Tab = keyof typeof tabs

export function LibraryPage() {
  const library = useLibrary()
  const agents = useAgents()
  const [tab, setTab] = useState<Tab>("skills")
  const error = library.error ?? agents.error
  return (
    <main className={panelClass}>
      <PageHeader title="Library" subtitle="Skills and MCP servers your agents can share" />
      <PageBody>
        <div className="flex flex-col gap-5">
          <div className="flex flex-wrap gap-2">
            {(Object.keys(tabs) as Tab[]).map((key) => (
              <Chip key={key} pressed={tab === key} onClick={() => setTab(key)}>
                {tabs[key]}
              </Chip>
            ))}
          </div>
          {error && <Notice error>{error.message}</Notice>}
          {library.data && agents.data && (
            <>
              {tab === "skills" && <Skills library={library.data} agents={agents.data} />}
              {tab === "mcp" && <McpServers library={library.data} agents={agents.data} />}
              {tab === "access" && <AccessMatrix library={library.data} agents={agents.data} />}
            </>
          )}
        </div>
      </PageBody>
    </main>
  )
}

type Props = { library: Library; agents: Agent[] }

function Skills({ library, agents }: Props) {
  const [open, setOpen] = useState<string | null>(null)
  if (library.skills.length === 0) {
    return (
      <Notice>
        No skills yet. Add a folder with a SKILL.md file to <Path>{library.skills_dir}</Path>.
      </Notice>
    )
  }
  return (
    <>
      <ul className="flex flex-col divide-y">
        {library.skills.map(({ name, description }) => (
          <li key={name} className="flex flex-wrap items-center gap-x-4 gap-y-2 py-3.5">
            <div className="min-w-0 flex-[1_1_240px]">
              <h2 className="font-semibold">{name}</h2>
              <p className="text-muted-foreground">{description}</p>
            </div>
            <UsedBy access="skills" item={name} agents={agents} />
            <Button variant="outline" onClick={() => setOpen(name)}>
              Open
            </Button>
          </li>
        ))}
      </ul>
      {open && <SkillDialog name={open} onClose={() => setOpen(null)} />}
    </>
  )
}

function SkillDialog({ name, onClose }: { name: string; onClose: () => void }) {
  const skill = useSkill(name)
  return (
    <Dialog open onOpenChange={onClose}>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{name}</DialogTitle>
          <DialogDescription>SKILL.md</DialogDescription>
        </DialogHeader>
        {skill.error && <Notice error>{skill.error.message}</Notice>}
        <pre className="max-h-[60dvh] overflow-auto rounded-xl bg-background p-4 font-mono text-[13px]/relaxed whitespace-pre-wrap">
          {skill.data?.text}
        </pre>
      </DialogContent>
    </Dialog>
  )
}

function McpServers({ library, agents }: Props) {
  if (library.mcp.length === 0 && library.problems.length === 0) {
    return (
      <Notice>
        No MCP servers yet. Add a YAML file for each server to <Path>{library.mcp_dir}</Path>.
      </Notice>
    )
  }
  return (
    <ul className="flex flex-col divide-y">
      {library.problems.map((problem) => (
        <li key={problem} role="alert" className="py-3.5 wrap-anywhere text-destructive">
          {problem}
        </li>
      ))}
      {library.mcp.map(({ name, target, settings }) => (
        <li key={name} className="flex flex-wrap items-center gap-x-4 gap-y-2 py-3.5">
          <div className="min-w-0 flex-[1_1_240px]">
            <h2 className="font-semibold">{name}</h2>
            <p className="font-mono text-[13px] wrap-anywhere text-muted-foreground">{target}</p>
            {settings.length > 0 && (
              <p className="text-[13px] text-muted-foreground">Uses {settings.join(", ")}</p>
            )}
          </div>
          <UsedBy access="mcp" item={name} agents={agents} />
        </li>
      ))}
    </ul>
  )
}

function UsedBy({ access, item, agents }: { access: Access; item: string; agents: Agent[] }) {
  const names = agents.filter((agent) => agent[access].includes(item)).map(({ name }) => name)
  return (
    <span className="text-[13px] text-muted-foreground">
      {names.length > 0 ? `Used by ${names.join(", ")}` : "Not used yet"}
    </span>
  )
}

function AccessMatrix({ library, agents }: Props) {
  const setAccess = useSetAccess()
  const columns = [
    ...library.skills.map(({ name }) => ({ access: "skills" as const, name })),
    ...library.mcp.map(({ name }) => ({ access: "mcp" as const, name })),
  ]
  if (agents.length === 0 || columns.length === 0) {
    return <Notice>Add an agent and a skill or MCP server first.</Notice>
  }
  return (
    <>
      <Notice>Tick to give access. Changes apply from the agent's next turn.</Notice>
      <div className="overflow-x-auto">
        <table className="w-full">
          <thead>
            <tr className="border-b text-sm">
              <th scope="col" className="p-2 text-left font-semibold">
                Agent
              </th>
              {columns.map(({ access, name }) => (
                <th key={`${access}/${name}`} scope="col" className="p-2 font-semibold whitespace-nowrap">
                  {name}
                  <span className="block text-[13px] font-normal text-muted-foreground">
                    {access === "skills" ? "Skill" : "MCP"}
                  </span>
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {agents.filter(({ name }) => name !== mainAgent).map((agent) => (
              <tr key={agent.name} className="border-b">
                <th scope="row" className="p-2 text-left font-semibold">
                  {agent.name}
                </th>
                {columns.map(({ access, name }) => (
                  <td key={`${access}/${name}`}>
                    <label className="grid h-11 cursor-pointer place-items-center">
                      <Checkbox
                        aria-label={`${agent.name} can use ${name}`}
                        checked={agent[access].includes(name)}
                        disabled={setAccess.isPending}
                        onCheckedChange={(checked) =>
                          setAccess.mutate({
                            agent: agent.name,
                            access,
                            item: name,
                            granted: checked === true,
                          })
                        }
                      />
                    </label>
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </>
  )
}

function Path({ children }: { children: string }) {
  return <code className="font-mono text-sm wrap-anywhere text-foreground">{children}</code>
}
