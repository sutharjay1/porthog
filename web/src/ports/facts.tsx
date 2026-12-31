import type { ReactNode } from "react"

import { cn } from "@/lib/utils"

/** Names on the left, what is known about them on the right. */
export function Facts({ children }: { children: ReactNode }) {
  return (
    <dl className="grid grid-cols-[minmax(4.75rem,auto)_1fr] content-start gap-x-4 gap-y-1">
      {children}
    </dl>
  )
}

interface FactProps {
  name: ReactNode
  icon: ReactNode
  /** The colour of the icon, when it means something. */
  tint?: string
  children: ReactNode
  /** For a row that only some screen sizes need. */
  className?: string
}

export function Fact({ name, icon, tint, children, className }: FactProps) {
  return (
    <div className={cn("contents", className)}>
      <dt className="flex gap-2 self-start text-foreground">
        <span
          className={cn(
            "flex h-5 items-center",
            tint ?? "text-muted-foreground"
          )}
        >
          {icon}
        </span>
        {name}
      </dt>
      <dd className="min-w-0 break-words">{children}</dd>
    </div>
  )
}
