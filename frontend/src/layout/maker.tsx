import { cn } from "cn"

/** The SoftPulze credit, shown in Settings and on the sign-in page. */
export function Maker({ className }: { className?: string }) {
  return (
    <a
      href="https://github.com/thesoftpulze"
      target="_blank"
      rel="noreferrer"
      className={cn(
        "inline-flex items-center gap-2 text-sm text-muted-foreground hover:text-foreground",
        className,
      )}
    >
      <img src="/brand/thesoftpulze-mark.svg" alt="" width={18} height={18} />
      <span>
        A free and open-source product of{" "}
        <strong className="font-semibold text-foreground">The SoftPulze</strong>
      </span>
    </a>
  )
}
