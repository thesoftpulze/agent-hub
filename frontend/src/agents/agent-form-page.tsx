import { Link, useNavigate, useParams } from "react-router"
import { AgentForm } from "@/agents/agent-form"
import { DeleteAgent } from "@/agents/delete-agent"
import { Button } from "@/components/ui/button"
import { Notice, PageBody, PageHeader } from "@/layout/page"
import { panelClass } from "@/layout/shell"
import { mainAgent, type AgentInput } from "@/lib/api"
import { useAgent, useSaveAgent } from "@/lib/queries"

const blank: AgentInput = {
  role: "",
  color: "sky",
  runtime: "opencode",
  provider: "opencode-go",
  model: "",
  workspace: null,
  skills: [],
  mcp: [],
  instructions: "",
}

export function NewAgentPage({ main }: { main?: boolean }) {
  const navigate = useNavigate()
  const save = useSaveAgent()
  const initial = main
    ? { ...blank, name: mainAgent, role: "Manages your agents" }
    : { ...blank, name: "" }
  return (
    <main className={panelClass}>
      <PageHeader
        title={main ? "Set up main" : "New agent"}
        subtitle={
          main ? "It creates, edits and messages your other agents, and asks before risky changes" : undefined
        }
      />
      <PageBody>
        <AgentForm
          initial={initial}
          isNew
          saving={save.isPending}
          onSave={(name, input) =>
            save.mutate(
              { name, input, isNew: true },
              { onSuccess: () => void navigate(`/agents/${name}`) }
            )
          }
        >
          <Button asChild variant="outline">
            <Link to="/">Cancel</Link>
          </Button>
        </AgentForm>
      </PageBody>
    </main>
  )
}

export function EditAgentPage() {
  const { name = "" } = useParams()
  return (
    <main className={panelClass}>
      <PageHeader title={`Edit ${name}`} />
      <PageBody>
        <EditAgent key={name} name={name} />
      </PageBody>
    </main>
  )
}

function EditAgent({ name }: { name: string }) {
  const navigate = useNavigate()
  const agent = useAgent(name)
  const save = useSaveAgent()
  if (agent.error) return <Notice error>{agent.error.message}</Notice>
  if (!agent.data) return <Notice>Loading…</Notice>
  return (
    <AgentForm
      initial={agent.data}
      saving={save.isPending}
      onSave={(_, input) =>
        save.mutate(
          { name, input, isNew: false },
          { onSuccess: () => void navigate(`/agents/${name}`) }
        )
      }
    >
      <Button asChild variant="outline">
        <Link to={`/agents/${name}`}>Cancel</Link>
      </Button>
      <DeleteAgent name={name} ownWorkspace={!agent.data.workspace} />
    </AgentForm>
  )
}
