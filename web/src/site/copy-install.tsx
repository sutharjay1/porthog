import { useEffect, useRef, useState } from "react"

import { Button } from "@/components/ui/button"
import { CodeBlock } from "@/components/ui/code-block"
import { useIcons } from "@/lib/icon-context"
import { cn } from "@/lib/utils"
import { trackCopy } from "@/site/analytics"

const shell = "curl -fsSL https://porthog.dev/install.sh | sh"

/** The page is built once for everyone, so it holds all three commands, and
 *  `shown` hides the ones that are not for the system index.html found. */
const systems = {
  macos: {
    name: "macOS",
    command: shell,
    shown: "in-data-[system=macos]:block",
  },
  linux: {
    name: "Linux",
    command: shell,
    shown: "in-data-[system=linux]:block",
  },
  windows: {
    name: "Windows, in PowerShell",
    command: "irm https://porthog.dev/install.ps1 | iex",
    shown: "in-data-[system=windows]:block",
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
      await navigator.clipboard.writeText(systems[system].command)
      trackCopy("install")
    } catch {
      copied = false
    }
    setStatus(copied ? "copied" : "failed")
    timer.current = setTimeout(() => setStatus("idle"), 1800)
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

function CopyLabel({ status }: { status: Status }) {
  const icons = useIcons()
  const faces = {
    idle: { icon: icons.copy, label: "Copy command" },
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
          {label}
          <Icon size={16} />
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
        <CopyLabel status={status} />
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
  const { name, command, shown } = systems[system]
  return (
    <div className={cn("hidden", shown)}>
      <CodeBlock
        title={name}
        code={command}
        wrap
        onCopy={() => trackCopy("install")}
        // On a phone the line breaks before the address, not before "sh".
        className="text-balance"
      />
    </div>
  )
}
