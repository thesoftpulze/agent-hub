import type { ReactNode } from "react"
import { Link } from "react-router"
import { toast } from "sonner"
import { Avatar, StatusText } from "@/agents/avatar"
import { Button } from "@/components/ui/button"
import { mainAgent, type AgentDetails } from "@/lib/api"
import { useNewSession, useRestart } from "@/lib/queries"

export function DetailsPanel({ agent }: { agent: AgentDetails }) {
  const newSession = useNewSession()
  const restart = useRestart()
  return (
    <div className="flex h-full flex-col gap-5 overflow-y-auto px-5 py-6">
      <div className="flex items-center gap-2.5">
        <Avatar name={agent.name} color={agent.color} large />
        <div className="min-w-0">
          <h2 className="text-[17px] font-semibold wrap-anywhere">{agent.name}</h2>
          <p className="text-muted-foreground">{agent.role}</p>
        </div>
      </div>
      <dl className="grid grid-cols-[76px_1fr] gap-x-2.5 gap-y-1.5">
        <Fact label="Status">
          <StatusText status={agent.status} />
        </Fact>
        <Fact label="Runtime">{agent.runtime}</Fact>
        <Fact label="Provider">{agent.provider}</Fact>
        <Fact label="Model">{agent.model}</Fact>
        <Fact label="Folder">{agent.workspace_dir}</Fact>
      </dl>
      {agent.name === mainAgent ? (
        <p className="text-muted-foreground">
          Can only manage your other agents. It has no shell or file access, and asks you before it
          deletes anything or gives access.
        </p>
      ) : (
        <>
          <Names title="Skills" names={agent.skills} />
          <Names title="MCP servers" names={agent.mcp} />
        </>
      )}
      <div className="flex flex-col gap-2">
        <Button asChild variant="outline">
          <Link to={`/agents/${agent.name}/edit`}>Edit</Link>
        </Button>
        <Button
          variant="outline"
          disabled={newSession.isPending}
          onClick={() =>
            newSession.mutate(agent.name, {
              onSuccess: () => toast.success("New session. The next message starts without earlier context."),
            })
          }
        >
          New session
        </Button>
        <Button
          variant="outline"
          disabled={restart.isPending}
          onClick={() =>
            restart.mutate(agent.name, {
              onSuccess: () => toast.success(`Restarted ${agent.name}`),
            })
          }
        >
          Restart
        </Button>
      </div>
    </div>
  )
}

function Fact({ label, children }: { label: string; children: ReactNode }) {
  return (
    <>
      <dt className="text-muted-foreground">{label}</dt>
      <dd className="wrap-anywhere">{children}</dd>
    </>
  )
}

function Names({ title, names }: { title: string; names: string[] }) {
  return (
    <div>
      <h3 className="font-semibold">{title}</h3>
      <p className="text-muted-foreground">{names.join(", ") || "None"}</p>
    </div>
  )
}
