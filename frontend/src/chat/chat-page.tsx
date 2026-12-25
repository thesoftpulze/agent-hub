import { useState } from "react"
import { PanelRightIcon } from "lucide-react"
import { Navigate, useParams } from "react-router"
import { Composer } from "@/chat/composer"
import { DetailsPanel } from "@/chat/details-panel"
import { Thread } from "@/chat/thread"
import { useStickToBottom } from "@/chat/use-stick-to-bottom"
import { Button } from "@/components/ui/button"
import { Sheet, SheetContent, SheetDescription, SheetTitle } from "@/components/ui/sheet"
import { Notice, PageBody, PageHeader } from "@/layout/page"
import { panelClass } from "@/layout/shell"
import type { AgentDetails } from "@/lib/api"
import { useAgent, useAgents, useDraft, useHistory } from "@/lib/queries"
import { useMediaQuery } from "@/lib/use-media-query"

const pageSize = 200

export function ChatPage() {
  const { name = "" } = useParams()
  const agent = useAgent(name)
  const agents = useAgents()
  if (agents.data && !agents.isFetching && !agents.data.some((other) => other.name === name)) {
    return <Navigate to="/" replace />
  }
  if (agent.data) return <Chat key={name} agent={agent.data} />
  return (
    <main className={panelClass}>
      <PageHeader title={name} />
      <PageBody>
        {agent.error && <Notice error>{agent.error.message}</Notice>}
      </PageBody>
    </main>
  )
}

function Chat({ agent }: { agent: AgentDetails }) {
  const wide = useMediaQuery("(min-width: 1120px)")
  const [panelOpen, setPanelOpen] = useState(true)
  const [drawerOpen, setDrawerOpen] = useState(false)
  const [limit, setLimit] = useState(pageSize)
  const history = useHistory(agent.name, limit)
  const draft = useDraft(agent.name)
  const { scroller, content, onScroll, scrollToBottom } = useStickToBottom()
  const open = wide ? panelOpen : drawerOpen
  const setOpen = wide ? setPanelOpen : setDrawerOpen

  return (
    <div className="flex min-h-0 flex-1">
      <main className={panelClass}>
        <PageHeader title={agent.name} subtitle={agent.role}>
          <Button
            variant="ghost"
            size="icon"
            aria-label="Details"
            aria-expanded={open}
            onClick={() => setOpen(!open)}
          >
            <PanelRightIcon className="size-5" />
          </Button>
        </PageHeader>
        <div ref={scroller} onScroll={onScroll} className="min-h-0 flex-1 overflow-y-auto">
          <div ref={content} className="mx-auto flex max-w-200 flex-col gap-6 px-4 pt-5 pb-8 md:px-6">
            {history.error && <Notice error>{history.error.message}</Notice>}
            {history.data && history.data.length >= limit && (
              <Button variant="outline" className="self-center" onClick={() => setLimit(limit + pageSize)}>
                Show earlier messages
              </Button>
            )}
            {history.data?.length === 0 && <Notice>No messages yet. Send one to start.</Notice>}
            {history.data && (
              <Thread agent={agent} entries={history.data} draft={draft.data} />
            )}
          </div>
        </div>
        <Composer agent={agent} onSent={scrollToBottom} />
      </main>
      {wide && panelOpen && (
        <aside aria-label="Details" className="w-72 shrink-0">
          <DetailsPanel agent={agent} />
        </aside>
      )}
      <Sheet open={!wide && drawerOpen} onOpenChange={setDrawerOpen}>
        <SheetContent className="w-80 bg-background">
          <SheetTitle className="sr-only">Details</SheetTitle>
          <SheetDescription className="sr-only">About {agent.name}</SheetDescription>
          <DetailsPanel agent={agent} />
        </SheetContent>
      </Sheet>
    </div>
  )
}
