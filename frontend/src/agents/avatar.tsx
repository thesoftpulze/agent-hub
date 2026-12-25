import { cn } from "cn"
import { isWorking, mainAgent, type Color, type Status } from "@/lib/api"

export const colorValues: Record<Color, string> = {
  sky: "#86b4d8",
  coral: "#dba08c",
  lilac: "#b3a5dc",
  moss: "#a9bf83",
  rose: "#d79ab2",
  mint: "#86c2b1",
}

const mainColor = "#d3bb8b"

const statusLabels: Record<Status, string> = {
  idle: "Idle",
  busy: "Working",
  elsewhere: "Working in a terminal",
  error: "Last turn failed",
  stopped: "Stopped",
}

export function Avatar({
  name,
  color = "sky",
  status,
  large,
}: {
  name: string
  color?: Color
  status?: Status
  large?: boolean
}) {
  const value = name === mainAgent ? mainColor : colorValues[color]
  return (
    <span
      className={cn(
        "relative grid shrink-0 place-items-center font-semibold uppercase",
        large ? "size-13 rounded-[18px] text-xl" : "size-8.5 rounded-xl text-[15px]"
      )}
      style={{
        background: `color-mix(in oklab, ${value} var(--tint), var(--card))`,
        color: `color-mix(in oklab, ${value} var(--ink), var(--foreground))`,
      }}
    >
      <span aria-hidden="true">{name.slice(0, 1)}</span>
      {status && <StatusDot status={status} />}
    </span>
  )
}

function StatusDot({ status }: { status: Status }) {
  return (
    <span
      role="img"
      aria-label={statusLabels[status]}
      className={cn(
        "absolute -right-1 -bottom-1 size-3.25 rounded-full border-2 border-background",
        status === "idle" && "bg-success",
        isWorking(status) &&
          "border-primary border-r-transparent bg-background motion-safe:animate-spin",
        status === "error" && "rounded-sm bg-destructive",
        status === "stopped" && "bg-muted-foreground"
      )}
    />
  )
}

export function StatusText({ status }: { status: Status }) {
  return statusLabels[status]
}
