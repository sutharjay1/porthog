import type { ReactNode } from "react"

import { cn } from "@/lib/utils"

/** Names on the left, what is known about them on the right. */
export function Facts({ children }: { children: ReactNode }) {
  return (
    <dl className="grid grid-cols-[minmax(4rem,auto)_1fr] content-start gap-x-4 gap-y-1">
      {children}
    </dl>
  )
}

interface FactProps {
  name: ReactNode
  children: ReactNode
  /** For a row that only some screen sizes need. */
  className?: string
}

export function Fact({ name, children, className }: FactProps) {
  return (
    <div className={cn("contents", className)}>
      <dt className="text-foreground">{name}</dt>
      <dd className="min-w-0 break-words">{children}</dd>
    </div>
  )
}
