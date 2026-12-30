import { useEffect, useRef, useState } from "react"

import { Button } from "@/components/ui/button"
import { useIcons } from "@/lib/icon-context"
import { useShape } from "@/lib/shape-context"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { trackCopy } from "@/site/analytics"
import { SweepButton, type Face } from "@/site/sweep-button"

const command = ["curl -fsSL", "https://porthog.dev/install.sh | sh"]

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

function useFaces(idle: string): Record<Status, Face> {
  const icons = useIcons()
  return {
    idle: { icon: icons.copy, label: idle },
    copied: { icon: icons.check, label: "Copied" },
    failed: { icon: icons.x, label: "Failed" },
  }
}

interface CopyLabelProps {
  status: Status
  idle: string
  iconSize?: number
}

function CopyLabel({ status, idle, iconSize = 16 }: CopyLabelProps) {
  const faces = useFaces(idle)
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
          <Icon size={iconSize} />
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
      <SweepButton
        faces={useFaces("Copy install command")}
        face={status}
        // A phone has no hover, so there the copy itself stretches the tile.
        swept={status !== "idle"}
        onClick={copy}
        aria-label="Copy install command"
      />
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
        "relative flex w-full items-center justify-between gap-3 bg-active p-2 pl-4 max-sm:px-3 max-sm:py-4"
      )}
    >
      <code
        ref={text}
        className={cn(typeClass("body"), "font-mono max-sm:text-[12px]")}
      >
        {command[0]}{" "}
        {/* Moves to the next line whole, so a phone never strands "sh". */}
        <span className="inline-block wrap-anywhere">{command[1]}</span>
      </code>
      {/* On a phone it sits beside the short first line. */}
      <span className="flex max-sm:absolute max-sm:top-2 max-sm:right-2">
        <Button
          variant="secondary"
          size="compact"
          onClick={copyOrSelect}
          aria-label="Copy install command"
        >
          <CopyLabel status={status} idle="Copy" iconSize={14} />
        </Button>
      </span>
      <Announce status={status} />
    </div>
  )
}
