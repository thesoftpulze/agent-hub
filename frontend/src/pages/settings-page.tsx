import { useTheme } from "next-themes"
import { Button } from "@/components/ui/button"
import { Maker } from "@/layout/maker"
import { Chip, Notice, PageBody, PageHeader, Section } from "@/layout/page"
import { panelClass } from "@/layout/shell"
import { useRuntimes, useSession, useSignOut, useSystem } from "@/lib/queries"

export function SettingsPage() {
  const system = useSystem()
  const runtimes = useRuntimes()
  const session = useSession()
  const signOut = useSignOut()
  const { theme, setTheme } = useTheme()
  return (
    <main className={panelClass}>
      <PageHeader title="Settings" subtitle={system.data && `Version ${system.data.version}`} />
      <PageBody>
        <Section title="Runtimes">
          {runtimes.isPending && <Notice>Checking…</Notice>}
          {runtimes.error && <Notice error>{runtimes.error.message}</Notice>}
          {runtimes.data?.map(({ name, info, error }) => (
            <div key={name} className="flex flex-wrap items-center gap-x-4 gap-y-1">
              <div className="min-w-0 flex-[1_1_240px]">
                <h3 className="font-semibold">{name}</h3>
                <p className="wrap-anywhere text-muted-foreground">
                  {error ?? signedIn(name, info?.providers ?? [])}
                </p>
              </div>
              {error ? (
                <span className="text-destructive">Not working</span>
              ) : (
                <span>{info?.providers.length ? "Ready" : "Not signed in"}</span>
              )}
            </div>
          ))}
          <Notice>
            To add OpenRouter or another provider, run opencode auth login in a terminal.
          </Notice>
        </Section>
        <Section title="Data folder">
          <div>
            <p className="font-mono text-sm wrap-anywhere">{system.data?.home}</p>
            <p className="text-muted-foreground">
              Agents, shared skills, MCP servers and history are stored here.
            </p>
          </div>
        </Section>
        <Section title="Sign-in">
          <Notice>
            {session.data?.required
              ? "To change the password, run agent-hub password on the server. That signs out every browser."
              : "No password is set, so Agent Hub only accepts connections from this machine. Run agent-hub password to set one."}
          </Notice>
          {session.data?.required && (
            <Button
              variant="secondary"
              className="self-start"
              disabled={signOut.isPending}
              onClick={() => signOut.mutate()}
            >
              Sign out
            </Button>
          )}
        </Section>
        <Section title="Theme">
          <div className="flex gap-2">
            <Chip pressed={theme === "dark"} onClick={() => setTheme("dark")}>
              Dark
            </Chip>
            <Chip pressed={theme === "light"} onClick={() => setTheme("light")}>
              Light
            </Chip>
          </div>
        </Section>
        <Section title="About">
          <div className="flex flex-col gap-1">
            <p>Agent Hub {system.data && `version ${system.data.version}`}</p>
            <p className="flex flex-wrap gap-x-4 text-muted-foreground">
              {aboutLinks.map(({ label, href }) => (
                <a
                  key={href}
                  className="hover:text-foreground"
                  href={href}
                  target="_blank"
                  rel="noreferrer"
                >
                  {label}
                </a>
              ))}
            </p>
          </div>
          <Maker className="self-start" />
        </Section>
      </PageBody>
    </main>
  )
}

const repository = "https://github.com/thesoftpulze/agent-hub"
const aboutLinks = [
  { label: "Documentation", href: "https://thesoftpulze.github.io/agent-hub/" },
  { label: "Source code", href: repository },
  { label: "Report a problem", href: `${repository}/issues` },
]

const signInCommands: Record<string, string> = {
  opencode: "opencode auth login",
  "claude-code": "claude auth login",
}

function signedIn(runtime: string, providers: { name: string }[]) {
  return providers.length > 0
    ? `Signed in to ${providers.map(({ name }) => name).join(", ")}`
    : `Run ${signInCommands[runtime]} in a terminal to use it.`
}
