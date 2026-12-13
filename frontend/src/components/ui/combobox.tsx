import { useRef, useState } from "react"
import { ChevronDownIcon } from "lucide-react"
import {
  Command,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/components/ui/command"
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover"
import { selectTriggerClass } from "@/components/ui/select"

/** A select with a search box, for lists too long to scroll. */
export function Combobox({
  value,
  options,
  onChange,
  required,
  placeholder,
  searchPlaceholder,
}: {
  value: string
  options: { id: string; name: string }[]
  onChange: (value: string) => void
  required?: boolean
  placeholder: string
  searchPlaceholder: string
}) {
  const [open, setOpen] = useState(false)
  const trigger = useRef<HTMLButtonElement>(null)
  const chosen = options.find(({ id }) => id === value)
  return (
    <Popover open={open} onOpenChange={setOpen}>
      <div className="relative">
        <PopoverTrigger
          ref={trigger}
          role="combobox"
          aria-expanded={open}
          data-placeholder={chosen ? undefined : ""}
          className={selectTriggerClass}
        >
          <span className="truncate">{chosen?.name ?? placeholder}</span>
          <ChevronDownIcon className="size-4 text-muted-foreground" />
        </PopoverTrigger>
        {/* Lets the browser's own form validation cover the button. */}
        <input
          tabIndex={-1}
          aria-hidden
          required={required}
          value={value}
          onChange={() => {}}
          onFocus={() => trigger.current?.focus()}
          className="pointer-events-none absolute inset-x-0 bottom-0 h-px opacity-0"
        />
      </div>
      <PopoverContent
        align="start"
        collisionPadding={8}
        className="w-(--radix-popover-trigger-width) min-w-80 max-w-[calc(100vw-1rem)] p-0"
      >
        <Command defaultValue={value} filter={matches}>
          <CommandInput placeholder={searchPlaceholder} className="text-base md:text-sm" />
          {/* Sized by all options, not the matches, so the popover stays put while typing. */}
          <CommandList
            className="max-h-[min(20rem,calc(var(--radix-popover-content-available-height,100vh)-3.5rem))]"
            style={{ height: `${Math.max(options.length * 2 + 0.5, 4.5)}rem` }}
          >
            <CommandEmpty>Nothing found</CommandEmpty>
            <CommandGroup>
              {options.map(({ id, name }) => (
                <CommandItem
                  key={id}
                  ref={id === value ? scrollToCentre : undefined}
                  value={id}
                  keywords={[name]}
                  data-checked={id === value}
                  className="pointer-coarse:py-2.5"
                  onSelect={() => {
                    onChange(id)
                    setOpen(false)
                  }}
                >
                  <span className="min-w-0 wrap-anywhere">{name}</span>
                </CommandItem>
              ))}
            </CommandGroup>
          </CommandList>
        </Command>
      </PopoverContent>
    </Popover>
  )
}

function scrollToCentre(item: HTMLElement | null) {
  item?.scrollIntoView({ block: "center" })
}

/** Every typed word has to appear; matches keep the list's order. */
function matches(value: string, search: string, keywords: string[] = []) {
  const text = [value, ...keywords].join(" ").toLowerCase()
  return search.toLowerCase().split(/\s+/).every((word) => text.includes(word)) ? 1 : 0
}
