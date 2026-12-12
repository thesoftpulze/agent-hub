import { useState, type ReactNode } from "react"
import { cn } from "cn"
import { colorValues } from "@/agents/avatar"
import { ModelFields } from "@/agents/model-fields"
import { Button } from "@/components/ui/button"
import { Checkbox } from "@/components/ui/checkbox"
import { Input } from "@/components/ui/input"
import { Textarea } from "@/components/ui/textarea"
import { Notice, Section } from "@/layout/page"
import { colors, mainAgent, type AgentInput } from "@/lib/api"
import { useLibrary } from "@/lib/queries"

type Values = AgentInput & { name: string }

export function AgentForm({
  initial,
  isNew,
  saving,
  onSave,
  children,
}: {
  initial: Values
  isNew?: boolean
  saving: boolean
  onSave: (name: string, input: AgentInput) => void
  children: ReactNode
}) {
  const [values, setValues] = useState(initial)
  const library = useLibrary()
  const isMain = initial.name === mainAgent
  const starterHint = !isNew
    ? undefined
    : isMain
      ? "Leave empty to use the standard instructions"
      : "Leave empty to start with the name and role"
  const nameIsFixed = !isNew || isMain
  const set = (change: Partial<Values>) => setValues({ ...values, ...change })

  return (
    <form
      className="flex flex-col gap-9"
      onSubmit={(event) => {
        event.preventDefault()
        const {
          name,
          role,
          color,
          runtime,
          provider,
          model,
          workspace,
          skills,
          mcp,
          instructions,
        } = values
        onSave(name, {
          role: role.trim(),
          color,
          runtime,
          provider,
          model,
          workspace: workspace?.trim() || null,
          skills,
          mcp,
          instructions,
        })
      }}
    >
      <Section title="Basics">
        <div className="grid gap-4 sm:grid-cols-2">
          <Field
            label="Name"
            hint={nameIsFixed ? "Can't be changed" : "Lowercase letters, digits, - and _"}
          >
            <Input
              value={values.name}
              onChange={(event) => set({ name: event.target.value })}
              disabled={nameIsFixed}
              required
              pattern="[a-z0-9][a-z0-9_\-]{0,63}"
              placeholder="sam"
              autoComplete="off"
              autoCapitalize="none"
            />
          </Field>
          <Field label="Role">
            <Input
              value={values.role}
              onChange={(event) => set({ role: event.target.value })}
              required
              placeholder="Backend developer"
              autoComplete="off"
            />
          </Field>
        </div>
        {!isMain && (
          <fieldset className="flex flex-col gap-2.5">
            <legend className="mb-2.5 font-medium">Colour</legend>
            <div className="flex flex-wrap gap-3.5">
              {colors.map((color) => (
                <button
                  key={color}
                  type="button"
                  aria-label={color}
                  aria-pressed={values.color === color}
                  onClick={() => set({ color })}
                  style={{ background: colorValues[color] }}
                  className={cn(
                    "size-11 rounded-xl focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ring",
                    values.color === color &&
                      "ring-2 ring-foreground ring-offset-3 ring-offset-card"
                  )}
                />
              ))}
            </div>
          </fieldset>
        )}
      </Section>
      <Section title="Instructions">
        <Field label="AGENTS.md" hint={starterHint}>
          <Textarea
            value={values.instructions}
            onChange={(event) => set({ instructions: event.target.value })}
            spellCheck={false}
            className="min-h-52 font-mono text-sm/relaxed"
          />
        </Field>
      </Section>
      <Section title="Model">
        <ModelFields values={values} onChange={set} />
      </Section>
      {!isMain && (
        <>
          <Section title="Workspace">
            <Field
              label="Folder"
              hint="An existing folder to work in. Leave empty to use a folder of its own."
            >
              <Input
                value={values.workspace ?? ""}
                onChange={(event) => set({ workspace: event.target.value })}
                placeholder="/home/me/projects/shop"
                className="font-mono"
                autoComplete="off"
                autoCapitalize="none"
                spellCheck={false}
              />
            </Field>
          </Section>
          <Section title="Access">
            {library.error && <Notice error>{library.error.message}</Notice>}
            {library.data && (
              <div className="grid gap-4 sm:grid-cols-2">
                <Choices
                  title="Skills"
                  options={library.data.skills.map(({ name, description }) => ({
                    name,
                    note: description,
                  }))}
                  chosen={values.skills}
                  onChange={(skills) => set({ skills })}
                />
                <Choices
                  title="MCP servers"
                  options={library.data.mcp.map(({ name, target }) => ({ name, note: target }))}
                  chosen={values.mcp}
                  onChange={(mcp) => set({ mcp })}
                />
              </div>
            )}
          </Section>
        </>
      )}
      <div className="flex flex-wrap gap-2.5">
        <Button type="submit" disabled={saving}>
          {isNew ? "Create agent" : "Save changes"}
        </Button>
        {children}
      </div>
    </form>
  )
}

export function Field({
  label,
  hint,
  children,
}: {
  label: string
  hint?: string
  children: ReactNode
}) {
  return (
    <label className="flex flex-col gap-1.5">
      <span className="font-medium">{label}</span>
      {children}
      {hint && <span className="text-[13px] text-muted-foreground">{hint}</span>}
    </label>
  )
}

function Choices({
  title,
  options,
  chosen,
  onChange,
}: {
  title: string
  options: { name: string; note: string }[]
  chosen: string[]
  onChange: (chosen: string[]) => void
}) {
  const missing = chosen
    .filter((name) => !options.some((option) => option.name === name))
    .map((name) => ({ name, note: "No longer in the library" }))
  return (
    <fieldset>
      <legend className="mb-1 font-medium">{title}</legend>
      {options.length + missing.length === 0 && <Notice>None in the library yet.</Notice>}
      {[...options, ...missing].map(({ name, note }) => (
        <label key={name} className="flex min-h-11 cursor-pointer items-start gap-3 py-2">
          <Checkbox
            className="mt-0.5"
            checked={chosen.includes(name)}
            onCheckedChange={(checked) =>
              onChange(
                checked === true ? [...chosen, name] : chosen.filter((other) => other !== name)
              )
            }
          />
          <span className="min-w-0">
            {name}
            <span className="line-clamp-2 text-[13px] wrap-anywhere text-muted-foreground">
              {note}
            </span>
          </span>
        </label>
      ))}
    </fieldset>
  )
}
