import { useEffect, useRef, useState } from "react"

import { Button } from "@/components/ui/button"
import { useIcons } from "@/lib/icon-context"
import { useShape } from "@/lib/shape-context"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { trackCopy } from "@/site/analytics"

const shell = ["curl -fsSL", "https://porthog.dev/install.sh | sh"]

/** Each command in two parts, so that a phone can break the line between them.
 *  The page is built once for everyone, so it holds all three, and `shown`
 *  hides the ones that are not for the system index.html found. */
const systems = {
  macos: {
    name: "macOS",
    command: shell,
    shown: "in-data-[system=macos]:flex",
  },
  linux: {
    name: "Linux",
    command: shell,
    shown: "in-data-[system=linux]:flex",
  },
  windows: {
    name: "Windows, in PowerShell",
    command: ["irm", "https://porthog.dev/install.ps1 | iex"],
    shown: "in-data-[system=windows]:flex",
  },
}

type System = keyof typeof systems

function visitorSystem() {
  return document.documentElement.dataset.system as System
}

type Status = "idle" | "copied" | "failed"

function useCopyCommand() {
  const [status, setStatus] = useState<Status>("idle")
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined)
  useEffect(() => () => clearTimeout(timer.current), [])

  async function copy(system: System) {
    clearTimeout(timer.current)
    let copied = true
    try {
      await navigator.clipboard.writeText(systems[system].command.join(" "))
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

interface CopyLabelProps {
  status: Status
  idle: string
  iconSize?: number
  /** Puts the icon after the label. */
  iconLast?: boolean
}

function CopyLabel({
  status,
  idle,
  iconSize = 16,
  iconLast = false,
}: CopyLabelProps) {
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
          {!iconLast && <Icon size={iconSize} />}
          {label}
          {iconLast && <Icon size={iconSize} />}
        </span>
      ))}
    </span>
  )
}

export function CopyInstall() {
  const { status, copy } = useCopyCommand()
  return (
    <>
      <Button onClick={() => copy(visitorSystem())} aria-label="Copy command">
        <CopyLabel status={status} idle="Copy command" iconLast />
      </Button>
      <Announce status={status} />
    </>
  )
}

export function InstallCommands() {
  return (
    <>
      <InstallCommand system="macos" />
      <InstallCommand system="linux" />
      <InstallCommand system="windows" />
    </>
  )
}

function InstallCommand({ system }: { system: System }) {
  const corners = useShape()
  const text = useRef<HTMLElement>(null)
  const { status, copy } = useCopyCommand()

  async function copyOrSelect() {
    // Select it when the browser refuses, so that one key press copies it.
    if (!(await copy(system)) && text.current)
      getSelection()?.selectAllChildren(text.current)
  }

  const { name, command, shown } = systems[system]
  const [start, rest] = command
  return (
    <div className={cn("hidden flex-col gap-2", shown)}>
      <h3 className={typeClass("body")}>{name}</h3>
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
          {start} {/* On a line of its own on a phone, clear of the button. */}
          <span className="block wrap-anywhere sm:inline-block">{rest}</span>
        </code>
        {/* On a phone it sits beside the short first line. */}
        <span className="flex max-sm:absolute max-sm:top-2 max-sm:right-2">
          <Button
            variant="secondary"
            size="compact"
            onClick={copyOrSelect}
            aria-label={`Copy the command for ${name}`}
          >
            <CopyLabel status={status} idle="Copy" iconSize={14} />
          </Button>
        </span>
        <Announce status={status} />
      </div>
    </div>
  )
}
