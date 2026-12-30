import { useEffect, useRef, useState } from "react"

import { Button } from "@/components/ui/button"
import { useIcons } from "@/lib/icon-context"
import { useShape } from "@/lib/shape-context"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { trackCopy } from "@/site/analytics"

const command = "curl -fsSL https://porthog.pages.dev/install.sh | sh"

interface CopyInstallProps {
  label: string
  /** Runs when the browser refuses, so the page can offer another way. */
  onFail?: () => void
}

export function CopyInstall({ label, onFail }: CopyInstallProps) {
  const icons = useIcons()
  const [status, setStatus] = useState<"idle" | "copied" | "failed">("idle")
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined)
  useEffect(() => () => clearTimeout(timer.current), [])
  const labels = { idle: label, copied: "Copied", failed: "Failed" }

  async function copy() {
    clearTimeout(timer.current)
    try {
      await navigator.clipboard.writeText(command)
      setStatus("copied")
      trackCopy("install")
    } catch {
      onFail?.()
      setStatus("failed")
    }
    timer.current = setTimeout(() => setStatus("idle"), 1800)
  }

  return (
    <>
      <Button
        leadingIcon={status === "copied" ? icons.check : icons.copy}
        onClick={copy}
        aria-label={status === "idle" ? "Copy install command" : undefined}
      >
        {/* Every label sits in one cell, so the button keeps its width. */}
        <span className="grid justify-items-start">
          {Object.entries(labels).map(([key, text]) => (
            <span
              key={key}
              aria-hidden={key !== status}
              className="col-start-1 row-start-1 aria-hidden:invisible"
            >
              {text}
            </span>
          ))}
        </span>
      </Button>
      <span role="status" className="sr-only">
        {status === "idle" ? "" : labels[status]}
      </span>
    </>
  )
}

export function InstallCommand() {
  const corners = useShape()
  const text = useRef<HTMLElement>(null)
  return (
    <div
      className={cn(
        corners.container,
        "flex w-full items-center justify-between gap-3 border border-border p-1 pl-4 max-sm:flex-col max-sm:items-stretch max-sm:p-3"
      )}
    >
      <code
        ref={text}
        className={cn(typeClass("body"), "font-mono break-words")}
      >
        {command}
      </code>
      <CopyInstall
        label="Copy"
        // Select it instead, so that one key press still copies it.
        onFail={() =>
          text.current && getSelection()?.selectAllChildren(text.current)
        }
      />
    </div>
  )
}
