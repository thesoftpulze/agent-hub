import { Link, Navigate } from "react-router"
import { Button } from "@/components/ui/button"
import { Notice, PageBody, PageHeader } from "@/layout/page"
import { panelClass } from "@/layout/shell"
import { useAgents } from "@/lib/queries"

export function HomePage() {
  const agents = useAgents()
  const first = agents.data?.[0]
  if (first) return <Navigate to={`/agents/${first.name}`} replace />
  return (
    <main className={panelClass}>
      <PageHeader title="Agent Hub" />
      <PageBody>
        {agents.error && <Notice error>{agents.error.message}</Notice>}
        {agents.data && (
          <div className="flex flex-col items-start gap-4">
            <p>Create your first agent: give it a name, a role and a model, then chat with it.</p>
            <Button asChild>
              <Link to="/agents/new">New agent</Link>
            </Button>
          </div>
        )}
      </PageBody>
    </main>
  )
}
