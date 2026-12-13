import { Field } from "@/agents/agent-form"
import { Combobox } from "@/components/ui/combobox"
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { Notice } from "@/layout/page"
import type { AgentInput } from "@/lib/api"
import { useRuntimes } from "@/lib/queries"

type Model = Pick<AgentInput, "runtime" | "provider" | "model">
type Option = { id: string; name: string }

/** Each choice narrows the next one. */
export function ModelFields({
  values,
  onChange,
}: {
  values: Model
  onChange: (change: Partial<Model>) => void
}) {
  const runtimes = useRuntimes()
  const runtime = runtimes.data?.find(({ name }) => name === values.runtime)
  const models = runtime?.info?.models ?? []
  const onlyProvider = (name: string) => {
    const offered = runtimes.data?.find((other) => other.name === name)?.info?.providers ?? []
    return offered.length === 1 ? offered[0]!.id : ""
  }
  const providerName = (id: string) =>
    runtime?.info?.providers.find((provider) => provider.id === id)?.name ?? id
  const providers = [...new Set(models.map(({ provider }) => provider))]

  return (
    <>
      <div className="grid gap-4 sm:grid-cols-3">
        <Choice
          label="Runtime"
          value={values.runtime}
          options={(runtimes.data ?? []).map(({ name }) => ({ id: name, name }))}
          onChange={(name) => onChange({ runtime: name, provider: onlyProvider(name), model: "" })}
        />
        <Choice
          label="Provider"
          value={values.provider}
          options={providers.map((id) => ({ id, name: providerName(id) }))}
          onChange={(provider) => onChange({ provider, model: "" })}
        />
        <Choice
          label="Model"
          searchable
          value={values.model}
          options={models
            .filter(({ provider }) => provider === values.provider)
            .map(({ name }) => ({ id: name, name }))}
          onChange={(model) => onChange({ model })}
        />
      </div>
      {runtimes.isPending && <Notice>Loading models…</Notice>}
      {(runtimes.error ?? runtime?.error) && (
        <Notice error>{runtimes.error?.message ?? runtime?.error}</Notice>
      )}
    </>
  )
}

/** Keeps showing a saved value that is no longer offered. */
function Choice({
  label,
  value,
  options,
  searchable,
  onChange,
}: {
  label: string
  value: string
  options: Option[]
  searchable?: boolean
  onChange: (value: string) => void
}) {
  const known = !value || options.some(({ id }) => id === value)
  const shown = known ? options : [{ id: value, name: value }, ...options]
  return (
    <Field label={label}>
      {searchable ? (
        <Combobox
          required
          value={value}
          options={shown}
          onChange={onChange}
          placeholder="Choose one"
          searchPlaceholder={`Search ${label.toLowerCase()}s`}
        />
      ) : (
        <Select required value={value} onValueChange={onChange}>
          <SelectTrigger>
            <SelectValue placeholder="Choose one" />
          </SelectTrigger>
          <SelectContent position="popper">
            <SelectGroup>
              {shown.map(({ id, name }) => (
                <SelectItem key={id} value={id} className="pointer-coarse:py-2.5">
                  {name}
                </SelectItem>
              ))}
            </SelectGroup>
          </SelectContent>
        </Select>
      )}
    </Field>
  )
}
