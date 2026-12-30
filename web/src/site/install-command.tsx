import { useEffect, useRef, useState } from "react"

import { Button } from "@/components/ui/button"
import { useIcons } from "@/lib/icon-context"
import { nestedRadius, useShape } from "@/lib/shape-context"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { trackCopy } from "@/site/analytics"

const command = "curl -fsSL https://porthog.pages.dev/install.sh | sh"

const labels = { idle: "Copy", copied: "Copied", failed: "Failed" }

export function InstallCommand() {
  const icons = useIcons()
  const corners = useShape()
  const [status, setStatus] = useState<keyof typeof labels>("idle")
  const text = useRef<HTMLElement>(null)
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined)
  useEffect(() => () => clearTimeout(timer.current), [])

  async function copy() {
    clearTimeout(timer.current)
    try {
      await navigator.clipboard.writeText(command)
      setStatus("copied")
      trackCopy("install")
    } catch {
      // Select it instead, so that one key press still copies it.
      if (text.current) getSelection()?.selectAllChildren(text.current)
      setStatus("failed")
    }
    timer.current = setTimeout(() => setStatus("idle"), 1800)
  }

  return (
    <div
      className={cn(
        corners.container,
        "flex w-full max-w-xl items-center justify-between gap-3 bg-surface-3 p-1.5 pl-4 shadow-surface-3 max-sm:flex-col max-sm:items-stretch max-sm:p-3"
      )}
    >
      <code
        ref={text}
        className={cn(typeClass("body"), "font-mono break-words")}
      >
        {command}
      </code>
      <Button
        leadingIcon={status === "copied" ? icons.check : icons.copy}
        onClick={copy}
        aria-label={status === "idle" ? "Copy install command" : undefined}
        style={{ borderRadius: nestedRadius(corners.containerRadius, 4) }}
      >
        {/* Every label sits in one cell, so the button keeps its width. */}
        <span className="grid justify-items-start">
          {Object.entries(labels).map(([key, label]) => (
            <span
              key={key}
              aria-hidden={key !== status}
              className="col-start-1 row-start-1 aria-hidden:invisible"
            >
              {label}
            </span>
          ))}
        </span>
      </Button>
      <span role="status" className="sr-only">
        {status === "idle" ? "" : labels[status]}
      </span>
    </div>
  )
}
