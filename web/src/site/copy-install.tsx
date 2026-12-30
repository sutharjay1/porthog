import { useEffect, useRef, useState } from "react"

import { Button } from "@/components/ui/button"
import { useIcons } from "@/lib/icon-context"
import { useShape } from "@/lib/shape-context"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { trackCopy } from "@/site/analytics"

const command = ["curl -fsSL", "https://porthog.pages.dev/install.sh | sh"]

type Status = "idle" | "copied" | "failed"

function useCopyCommand() {
  const [status, setStatus] = useState<Status>("idle")
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined)
  useEffect(() => () => clearTimeout(timer.current), [])

  async function copy() {
    clearTimeout(timer.current)
    let copied = true
    try {
      await navigator.clipboard.writeText(command.join(" "))
      trackCopy("install")
    } catch {
      copied = false
    }
    setStatus(copied ? "copied" : "failed")
    timer.current = setTimeout(() => setStatus("idle"), 1800)
    return copied
  }

  return { status, copy }
}

function Announce({ status }: { status: Status }) {
  return (
    <span role="status" className="sr-only">
      {status === "copied" && "Copied"}
      {status === "failed" && "Copy failed"}
    </span>
  )
}

function CopyLabel({ status, idle }: { status: Status; idle: string }) {
  const icons = useIcons()
  const faces = {
    idle: { icon: icons.copy, label: idle },
    copied: { icon: icons.check, label: "Copied" },
    failed: { icon: icons.x, label: "Failed" },
  }
  return (
    // The faces share one cell, so the button keeps its width and each one
    // sits in the middle of it.
    <span className="grid">
      {Object.entries(faces).map(([key, { icon: Icon, label }]) => (
        <span
          key={key}
          aria-hidden={key !== status}
          className="col-start-1 row-start-1 flex items-center justify-center gap-1.5 aria-hidden:invisible"
        >
          <Icon size={16} />
          {label}
        </span>
      ))}
    </span>
  )
}

export function CopyInstall() {
  const { status, copy } = useCopyCommand()
  return (
    <>
      <Button onClick={copy} aria-label="Copy install command">
        <CopyLabel status={status} idle="Copy install command" />
      </Button>
      <Announce status={status} />
    </>
  )
}

export function InstallCommand() {
  const corners = useShape()
  const text = useRef<HTMLElement>(null)
  const { status, copy } = useCopyCommand()

  async function copyOrSelect() {
    // Select it when the browser refuses, so that one key press copies it.
    if (!(await copy()) && text.current)
      getSelection()?.selectAllChildren(text.current)
  }

  return (
    <div
      className={cn(
        corners.container,
        "flex w-full items-center justify-between gap-3 bg-active p-1 pl-4 max-sm:flex-col max-sm:items-stretch max-sm:p-1"
      )}
    >
      <code
        ref={text}
        className={cn(
          typeClass("body"),
          "font-mono max-sm:px-3 max-sm:pt-2 max-sm:text-[12px]"
        )}
      >
        {command[0]}{" "}
        {/* Moves to the next line whole, so a phone never strands "sh". */}
        <span className="inline-block wrap-anywhere">{command[1]}</span>
      </code>
      <Button
        variant="secondary"
        onClick={copyOrSelect}
        aria-label="Copy install command"
      >
        <CopyLabel status={status} idle="Copy" />
      </Button>
      <Announce status={status} />
    </div>
  )
}
