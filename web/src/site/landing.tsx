import { useEffect, useRef, useState } from "react"

import {
  Card,
  CardDescription,
  CardGroup,
  CardHeader,
  CardMedia,
  CardTitle,
} from "@/components/ui/card"
import { Tabs, TabsItem } from "@/components/ui/tabs"
import { fontWeights } from "@/lib/font-weight"
import { useIcons } from "@/lib/icon-context"
import { useShape } from "@/lib/shape-context"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { icons } from "@/ports/icons"
import { Logo } from "@/ports/logo"
import { PortsView } from "@/ports/ports-view"
import { ThemeButton } from "@/ports/theme"
import { trackCopy } from "@/site/analytics"
import { InstallCommand } from "@/site/install-command"
import { sample } from "@/site/sample"
import { terminalTable } from "@/site/terminal"
import { XLogo } from "@/site/x-logo"

const commands = [
  { command: "porthog", meaning: "List every port", icon: icons.terminal },
  {
    command: "porthog ui",
    meaning: "Open the browser view",
    icon: icons.window,
  },
  { command: "porthog 3000", meaning: "Look at one port", icon: icons.port },
]

export function Landing() {
  return (
    <div className="mx-auto flex max-w-3xl flex-col gap-8 px-5 pt-4 pb-8 sm:gap-10">
      <header className="flex items-center justify-between">
        <Logo />
        <ThemeButton />
      </header>

      <main className="flex flex-col gap-8">
        <section className="flex flex-col gap-4">
          <h1
            className="text-[length:clamp(1.75rem,5vw,2.25rem)] leading-[1.15] text-balance"
            style={{ fontVariationSettings: fontWeights.semibold }}
          >
            See which localhost port is hogging your Mac
          </h1>
          <p className={cn(typeClass("title"), "text-muted-foreground")}>
            Every port in use, with the memory and CPU behind it.
          </p>
          <InstallCommand />
        </section>
        <Preview />
        <Commands />
      </main>

      <footer
        className={cn(
          typeClass("body"),
          "flex flex-wrap justify-between gap-x-6 gap-y-2 text-muted-foreground"
        )}
      >
        <p>Read only. For Macs with Apple silicon.</p>
        <a
          href="https://x.com/sutharjay0"
          target="_blank"
          rel="noreferrer"
          aria-label="@sutharjay0 on X"
          className="relative flex items-center gap-1.5 after:absolute after:-inset-x-2 after:-inset-y-3 hover:text-foreground"
        >
          <XLogo size={13} />
          @sutharjay0
        </a>
      </footer>
    </div>
  )
}

/** Both panels share one cell, so the page keeps its height between them. */
function Preview() {
  const corners = useShape()
  const [view, setView] = useState(0)
  const panel = (index: number) => ({
    role: "tabpanel",
    id: `view-panel-${index}`,
    "aria-labelledby": `view-tab-${index}`,
    inert: view !== index,
    className: cn(
      "col-start-1 row-start-1 min-w-0 p-4 sm:p-5",
      view !== index && "invisible"
    ),
  })
  return (
    <section className={cn(corners.container, "border border-border")}>
      <div className="border-b border-border p-2">
        <Tabs
          selectedIndex={view}
          onSelect={setView}
          idPrefix="view"
          aria-label="Example"
        >
          <TabsItem index={0} label="Browser" icon={icons.window} />
          <TabsItem index={1} label="Terminal" icon={icons.terminal} />
        </Tabs>
      </div>
      <div className="grid">
        <div {...panel(0)}>
          <PortsView snapshot={sample} heading="h2" links={false} simple />
        </div>
        <div {...panel(1)}>
          <pre
            tabIndex={0}
            aria-label="What porthog prints"
            className={cn(typeClass("caption"), "overflow-x-auto font-mono")}
          >
            {`$ porthog\n${terminalTable(sample.processes)}`}
          </pre>
        </div>
      </div>
    </section>
  )
}

function Commands() {
  const { check } = useIcons()
  const [copied, setCopied] = useState<string | null>(null)
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined)
  useEffect(() => () => clearTimeout(timer.current), [])

  async function copy(command: string) {
    clearTimeout(timer.current)
    try {
      await navigator.clipboard.writeText(command)
    } catch {
      return
    }
    setCopied(command)
    trackCopy(command)
    timer.current = setTimeout(() => setCopied(null), 1800)
  }

  return (
    <section aria-label="Commands">
      <CardGroup columns={3} border="outlined">
        {commands.map(({ command, meaning, icon }) => (
          <Card
            key={command}
            label={`Copy ${command}`}
            onClick={() => copy(command)}
          >
            <CardHeader>
              <CardMedia icon={copied === command ? check : icon} />
              <CardTitle>
                <span className="font-mono">{command}</span>
              </CardTitle>
              <CardDescription>
                {copied === command ? "Copied" : meaning}
              </CardDescription>
            </CardHeader>
          </Card>
        ))}
      </CardGroup>
      <span role="status" className="sr-only">
        {copied ? `Copied ${copied}` : ""}
      </span>
    </section>
  )
}
