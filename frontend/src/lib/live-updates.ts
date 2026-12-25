import { useEffect, useState } from "react"
import { useQueryClient, type QueryClient } from "@tanstack/react-query"
import type { Agent, AgentDetails, Draft, Entry, Update } from "@/lib/api"
import { keys } from "@/lib/queries"

/** Keeps the cached data current while the page is open. Returns whether it is connected. */
export function useLiveUpdates() {
  const client = useQueryClient()
  const [connected, setConnected] = useState(true)

  useEffect(() => {
    const source = new EventSource("/api/updates")
    const refresh = () => {
      for (const queryKey of [keys.agents, keys.brokenAgents, ["history"], keys.activity]) {
        void client.invalidateQueries({ queryKey })
      }
      // Pieces may be missing now, so wait for the saved reply.
      client.setQueriesData<Draft>({ queryKey: ["draft"] }, null)
    }
    source.addEventListener("open", () => {
      setConnected(true)
      refresh()
    })
    source.addEventListener("error", () => {
      setConnected(false)
      if (source.readyState === EventSource.CLOSED) {
        void client.invalidateQueries({ queryKey: keys.session })
      }
    })
    source.addEventListener("resync", refresh)
    source.addEventListener("update", (event: MessageEvent<string>) => {
      if (event.data !== "</stream>") {
        apply(client, JSON.parse(event.data) as Update)
      }
    })
    return () => source.close()
  }, [client])

  return connected
}

/** Applies one live update to the cached data. Exported for tests. */
export function apply(client: QueryClient, update: Update) {
  if (update.type === "delta") {
    const { agent, turn, text, first } = update
    client.setQueryData<Draft>(keys.draft(agent), (draft) => {
      if (first) return { turn, text }
      return draft?.turn === turn ? { turn, text: draft.text + text } : null
    })
  } else if (update.type === "entry") {
    if (update.kind !== "user" && update.kind !== "main" && update.kind !== "ask") {
      client.setQueryData<Draft>(keys.draft(update.agent), null)
    }
    addEntry(client, keys.history(update.agent), (entries) =>
      [...entries, update].sort((a, b) => a.turn - b.turn || a.id - b.id)
    )
    addEntry(client, keys.activity, (entries) => [update, ...entries])
  } else if (update.type === "status") {
    const { agent: name, status } = update
    client.setQueryData<Agent[]>(keys.agents, (agents) =>
      agents?.map((agent) => (agent.name === name ? { ...agent, status } : agent))
    )
    client.setQueryData<AgentDetails>(
      keys.agent(name),
      (agent) => agent && { ...agent, status }
    )
  } else if (update.type === "agents_changed") {
    void client.invalidateQueries({ queryKey: keys.agents })
    void client.invalidateQueries({ queryKey: keys.brokenAgents })
    void client.invalidateQueries({ queryKey: keys.activity })
  }

  function addEntry(
    client: QueryClient,
    queryKey: string[],
    add: (entries: Entry[]) => Entry[]
  ) {
    if (client.isFetching({ queryKey }) > 0) {
      // The response under way may have been read before this entry was saved.
      void client.invalidateQueries({ queryKey })
      return
    }
    client.setQueriesData<Entry[]>({ queryKey }, (entries) =>
      entries && !entries.some((entry) => entry.id === (update as Entry).id)
        ? add(entries)
        : entries
    )
  }
}
