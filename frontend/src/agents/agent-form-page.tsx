import { Link, useNavigate, useParams } from "react-router"
import { AgentForm } from "@/agents/agent-form"
import { DeleteAgent } from "@/agents/delete-agent"
import { Button } from "@/components/ui/button"
import { Notice, PageBody, PageHeader } from "@/layout/page"
import { panelClass } from "@/layout/shell"
import type { AgentInput } from "@/lib/api"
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

export function AgentFormPage() {
  const { name } = useParams()
  return (
    <main className={panelClass}>
      <PageHeader title={name ? `Edit ${name}` : "New agent"} />
      <PageBody>{name ? <EditAgent key={name} name={name} /> : <NewAgent />}</PageBody>
    </main>
  )
}

function NewAgent() {
  const navigate = useNavigate()
  const save = useSaveAgent()
  return (
    <AgentForm
      initial={{ name: "", ...blank }}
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
