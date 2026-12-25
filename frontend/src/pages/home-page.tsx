import { Navigate } from "react-router"
import { Notice, PageBody, PageHeader } from "@/layout/page"
import { panelClass } from "@/layout/shell"
import { mainAgent } from "@/lib/api"
import { useAgents } from "@/lib/queries"
import { FirstRun } from "@/setup/first-run"

export function HomePage() {
  const agents = useAgents()
  const first = agents.data?.find(({ name }) => name === mainAgent) ?? agents.data?.[0]
  if (first) return <Navigate to={`/agents/${first.name}`} replace />
  return (
    <main className={panelClass}>
      <PageHeader title="Welcome to Agent Hub" />
      <PageBody>
        {agents.error && <Notice error>{agents.error.message}</Notice>}
        {agents.data && <FirstRun />}
      </PageBody>
    </main>
  )
}
