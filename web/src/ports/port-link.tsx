import { Tooltip } from "@/components/ui/tooltip"
import { cn } from "@/lib/utils"
import { icons } from "@/ports/icons"

export function PortLink({ port, link }: { port: number; link: boolean }) {
  if (!link) return <span>{port}</span>
  return (
    <a
      href={`http://localhost:${port}`}
      target="_blank"
      rel="noreferrer"
      aria-label={`Open localhost:${port}`}
      className="underline-offset-4 hover:underline focus-visible:underline"
    >
      {port}
    </a>
  )
}

export function OpenToNetwork({ className }: { className?: string }) {
  return (
    <Tooltip content="Open to your network">
      <span
        tabIndex={0}
        role="img"
        aria-label="Open to your network"
        className={cn("text-muted-foreground", className)}
      >
        <icons.network size={14} />
      </span>
    </Tooltip>
  )
}
