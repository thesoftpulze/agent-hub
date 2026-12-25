import { type ReactNode, useState } from "react"
import { Link } from "react-router"
import { CheckIcon, CircleIcon, CopyIcon, RefreshCwIcon } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Maker } from "@/layout/maker"
import { Notice, Section } from "@/layout/page"
import type { Runtime } from "@/lib/api"
import { useRuntimes, useSystem } from "@/lib/queries"

/** Shown until the first agent exists: what is ready, and the command for each missing piece. */
export function FirstRun() {
  const runtimes = useRuntimes()
  const system = useSystem()
  const docker = system.data?.docker ?? false
  const ready = runtimes.data?.some(isReady) ?? false
  return (
    <>
      <p>
        Agent Hub runs your agents through a runtime: opencode, Claude Code or both. Get one ready,
        then create your first agent.
      </p>
      <Section title="1. Get a runtime ready">
        {runtimes.isPending && <Notice>Checking…</Notice>}
        {runtimes.error && <Notice error>{runtimes.error.message}</Notice>}
        {runtimes.data?.map((runtime) => (
          <RuntimeStep key={runtime.name} runtime={runtime} docker={docker} />
        ))}
        <Button
          variant="secondary"
          className="self-start"
          disabled={runtimes.isFetching}
          onClick={() => runtimes.refetch()}
        >
          <RefreshCwIcon />
          {runtimes.isFetching ? "Checking…" : "Check again"}
        </Button>
      </Section>
      <Section title="2. Create your first agent">
        <p className="text-muted-foreground">
          Give it a name, a role and a model, then chat with it.
          {!ready && " You can create it now, but it can only answer once a runtime is ready."}
        </p>
        <Button asChild className="self-start">
          <Link to="/new-agent">New agent</Link>
        </Button>
      </Section>
      <p className="text-muted-foreground">
        Stuck? The{" "}
        <a
          className="underline underline-offset-4 hover:text-foreground"
          href="https://thesoftpulze.github.io/agent-hub/guide/getting-started"
          target="_blank"
          rel="noreferrer"
        >
          getting started guide
        </a>{" "}
        has every step.
      </p>
      <Maker className="self-start" />
    </>
  )
}

const labels: Record<string, string> = { opencode: "opencode", "claude-code": "Claude Code" }

function RuntimeStep({ runtime, docker }: { runtime: Runtime; docker: boolean }) {
  const { name, info, error } = runtime
  const label = labels[name] ?? name
  const prefix = docker ? "docker compose exec hub " : ""
  if (isReady(runtime)) {
    return (
      <Step done title={label}>
        Signed in to {info?.providers.map(({ name }) => name).join(", ")}.
      </Step>
    )
  }
  if (error) {
    const install = installCommand(name, docker)
    return (
      <Step title={label}>
        {install ? "Install it:" : "Not installed or not working."}
        {install ? <Command text={install} /> : <InstallLink runtime={name} />}
        <span className="text-[13px] wrap-anywhere">{error}</span>
      </Step>
    )
  }
  return (
    <Step title={label}>
      Installed. Sign in to a provider:
      <Command text={`${prefix}${signInCommands[name] ?? `${name} auth login`}`} />
    </Step>
  )
}

const signInCommands: Record<string, string> = {
  opencode: "opencode auth login",
  "claude-code": "claude auth login",
}

/** Commands that are known to work; outside Docker, the runtime's own site says how to install it. */
function installCommand(runtime: string, docker: boolean) {
  if (docker && runtime === "claude-code") return "docker compose exec hub install-claude-code"
  return null
}

const installPages: Record<string, string> = {
  opencode: "https://opencode.ai",
  "claude-code": "https://code.claude.com",
}

function InstallLink({ runtime }: { runtime: string }) {
  const page = installPages[runtime]
  if (!page) return null
  return (
    <a
      className="self-start underline underline-offset-4 hover:text-foreground"
      href={page}
      target="_blank"
      rel="noreferrer"
    >
      How to install {labels[runtime] ?? runtime}
    </a>
  )
}

function isReady({ info, error }: Runtime) {
  return !error && (info?.providers.length ?? 0) > 0
}

function Step({
  title,
  done,
  children,
}: {
  title: string
  done?: boolean
  children: ReactNode
}) {
  return (
    <div className="flex gap-3">
      {done ? (
        <CheckIcon className="mt-0.5 size-5 shrink-0 text-primary" aria-label="Ready" />
      ) : (
        <CircleIcon
          className="mt-0.5 size-5 shrink-0 text-muted-foreground"
          aria-label="Not ready"
        />
      )}
      <div className="flex min-w-0 flex-col gap-2">
        <h3 className="font-semibold">{title}</h3>
        <div className="flex flex-col gap-2 text-muted-foreground">{children}</div>
      </div>
    </div>
  )
}

function Command({ text }: { text: string }) {
  const [copied, setCopied] = useState(false)
  return (
    <div className="flex max-w-full items-center gap-1 self-start rounded-lg bg-muted py-1 pr-1 pl-3">
      <code className="min-w-0 font-mono text-sm wrap-anywhere text-foreground">{text}</code>
      <Button
        variant="ghost"
        size="icon"
        aria-label={copied ? "Copied" : "Copy command"}
        onClick={() =>
          navigator.clipboard?.writeText(text).then(() => {
            setCopied(true)
            setTimeout(() => setCopied(false), 1500)
          })
        }
      >
        {copied ? <CheckIcon /> : <CopyIcon />}
      </Button>
    </div>
  )
}
