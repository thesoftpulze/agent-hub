import {
  keepPreviousData,
  useMutation,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query"
import { api, type Access, type AgentInput, type Draft } from "@/lib/api"

export const keys = {
  session: ["session"],
  agents: ["agents"],
  agent: (name: string) => ["agents", name],
  history: (name: string) => ["history", name],
  draft: (name: string) => ["draft", name],
  activity: ["activity"],
  brokenAgents: ["broken-agents"],
}

export const useSession = () =>
  useQuery({ queryKey: keys.session, queryFn: api.session })

export function useSignIn() {
  const client = useQueryClient()
  return useMutation({
    mutationFn: api.signIn,
    onSuccess: () => client.invalidateQueries({ queryKey: keys.session }),
    meta: { showsError: true },
  })
}

export function useSignOut() {
  const client = useQueryClient()
  return useMutation({
    mutationFn: api.signOut,
    onSuccess: () => client.resetQueries(),
  })
}

export const useAgents = () =>
  useQuery({ queryKey: keys.agents, queryFn: api.agents })

export const useBrokenAgents = () =>
  useQuery({ queryKey: keys.brokenAgents, queryFn: api.brokenAgents })

export const useAgent = (name: string) =>
  useQuery({ queryKey: keys.agent(name), queryFn: () => api.agent(name) })

export const useHistory = (name: string, limit: number) =>
  useQuery({
    queryKey: [...keys.history(name), limit],
    queryFn: () => api.history(name, limit),
    placeholderData: (previous, query) =>
      query?.queryKey[1] === name ? keepPreviousData(previous) : undefined,
  })

export const useActivity = () =>
  useQuery({ queryKey: keys.activity, queryFn: api.activity })

export const useLibrary = () =>
  useQuery({ queryKey: ["library"], queryFn: api.library })

export const useSkill = (name: string) =>
  useQuery({ queryKey: ["skill", name], queryFn: () => api.skill(name) })

/** Filled by live updates only; never fetched. */
export const useDraft = (name: string) =>
  useQuery<Draft>({
    queryKey: keys.draft(name),
    queryFn: () => null,
    initialData: null,
    staleTime: Infinity,
    enabled: false,
  })

export const useSystem = () =>
  useQuery({ queryKey: ["system"], queryFn: api.system })

export const useUpdateStatus = () =>
  useQuery({ queryKey: ["update"], queryFn: api.update, staleTime: 3_600_000 })

export const useRuntimes = () =>
  useQuery({
    queryKey: ["runtimes"],
    queryFn: api.runtimes,
    staleTime: 60_000,
  })

function useAgentMutation<T, R>(mutationFn: (input: T) => Promise<R>) {
  const client = useQueryClient()
  return useMutation({
    mutationFn,
    onSuccess: () => client.invalidateQueries({ queryKey: keys.agents }),
  })
}

export const useSaveAgent = () =>
  useAgentMutation(
    ({ name, input, isNew }: { name: string; input: AgentInput; isNew: boolean }) =>
      isNew ? api.createAgent(name, input) : api.updateAgent(name, input)
  )

export const useSetAccess = () =>
  useAgentMutation(
    (change: { agent: string; access: Access; item: string; granted: boolean }) =>
      api.setAccess(change.agent, change.access, change.item, change.granted)
  )

export const useRestart = () => useAgentMutation(api.restart)

export const useNewSession = () => useMutation({ mutationFn: api.newSession })

export const useAnswer = () =>
  useMutation({
    mutationFn: ({ ask, approved }: { ask: number; approved: boolean }) =>
      api.answer(ask, approved),
  })

export const useCancel = () => useMutation({ mutationFn: api.cancel })

export function useDeleteAgent() {
  const client = useQueryClient()
  return useMutation({
    mutationFn: api.deleteAgent,
    onSuccess: (_, name) => {
      client.removeQueries({ queryKey: keys.agent(name) })
      client.removeQueries({ queryKey: keys.history(name) })
      void client.invalidateQueries({ queryKey: keys.activity })
      return client.invalidateQueries({ queryKey: keys.agents, exact: true })
    },
  })
}

export function useSend(name: string) {
  const client = useQueryClient()
  return useMutation({
    mutationFn: (text: string) => api.send(name, text),
    onSuccess: () => client.invalidateQueries({ queryKey: keys.history(name) }),
  })
}
