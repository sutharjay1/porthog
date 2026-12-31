import { useEffect, useState } from "react"

import { Button } from "@/components/ui/button"
import { Tooltip } from "@/components/ui/tooltip"
import type { IconComponent } from "@/lib/icon-context"
import { cn } from "@/lib/utils"
import { icons } from "@/ports/icons"

const SHOWN = 1500
/** Long enough to read, and to type over. */
const SHOWN_FAILED = 8000

interface CopyButtonProps {
  label: string
  value: string
  icon?: IconComponent
}

/** Copies a short text. Resting on it shows exactly what. */
export function CopyButton({
  label,
  value,
  icon = icons.copy,
}: CopyButtonProps) {
  const [result, setResult] = useState<"copied" | "failed" | null>(null)
  useEffect(() => {
    if (!result) return
    const timer = setTimeout(
      () => setResult(null),
      result === "failed" ? SHOWN_FAILED : SHOWN
    )
    return () => clearTimeout(timer)
  }, [result])

  async function copy() {
    try {
      await navigator.clipboard.writeText(value)
      setResult("copied")
    } catch {
      setResult("failed")
    }
  }

  return (
    <>
      <Tooltip content={value}>
        <Button
          variant="tertiary"
          size="compact"
          leadingIcon={result === "copied" ? icons.copied : icon}
          onClick={copy}
        >
          {label}
        </Button>
      </Tooltip>
      <span role="status" className={cn(result !== "failed" && "sr-only")}>
        {result === "copied" && `Copied ${value}`}
        {result === "failed" && `Could not copy ${value}`}
      </span>
    </>
  )
}
