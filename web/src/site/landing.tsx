import { fontWeights } from "@/lib/font-weight"
import { useShape } from "@/lib/shape-context"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { Logo } from "@/ports/logo"
import { PortsView } from "@/ports/ports-view"
import { ThemeButton } from "@/ports/theme"
import { InstallCommand } from "@/site/install-command"
import { sample } from "@/site/sample"
import { terminalTable } from "@/site/terminal"

const commands = [
  ["porthog", "List every port in use, largest memory first"],
  ["porthog ui", "Open the same list in your browser"],
  ["porthog 3000", "Show what runs on one port"],
  ["porthog --dev", "Leave out macOS and installed apps"],
  ["porthog --json", "Print the list for a script"],
]

const heading = { fontVariationSettings: fontWeights.semibold }
const prose = cn(
  typeClass("title"),
  "max-w-[52ch] text-pretty text-muted-foreground"
)

export function Landing() {
  const corners = useShape()
  return (
    <div className="mx-auto flex max-w-4xl flex-col gap-12 px-5 pt-5 pb-10 sm:gap-20 sm:px-8">
      <header className="flex items-center justify-between">
        <Logo />
        <ThemeButton />
      </header>

      <main className="flex flex-col gap-16 sm:gap-24">
        <section className="flex flex-col gap-10">
          <div className="flex flex-col gap-5">
            {/* Letters this large look too far apart as they are. */}
            {/* eslint-disable ff/no-case-or-tracking -- see above */}
            <h1
              className="max-w-[16ch] text-[length:clamp(2.25rem,7vw,3.5rem)] leading-[1.06] tracking-[-0.025em]"
              style={heading}
            >
              See which localhost port is hogging your Mac
            </h1>
            {/* eslint-enable ff/no-case-or-tracking */}
            <p className={prose}>
              Porthog lists every port in use on your Mac, with the memory and
              CPU of the process behind it. Look in the terminal or in your
              browser.
            </p>
            <InstallCommand />
          </div>

          <figure className="flex flex-col gap-3">
            <div
              className={cn(
                corners.container,
                "bg-surface-2 p-4 shadow-surface-3 sm:-mx-3 sm:p-3 sm:pt-6"
              )}
            >
              <PortsView snapshot={sample} heading="h2" links={false} />
            </div>
            <figcaption
              className={cn(typeClass("caption"), "text-muted-foreground")}
            >
              The browser view with sample data. Sort it, search it or open a
              row.
            </figcaption>
          </figure>
        </section>

        <section className="flex flex-col gap-6">
          <div className="flex flex-col gap-2">
            <h2 className={typeClass("display")} style={heading}>
              Or stay in the terminal
            </h2>
            <p className={prose}>
              One small Rust program asks macOS directly, so it needs no Node,
              no background service and no password.
            </p>
          </div>
          <pre
            tabIndex={0}
            aria-label="What porthog prints"
            className={cn(
              typeClass("caption"),
              corners.container,
              "overflow-x-auto bg-muted p-4 font-mono sm:p-5"
            )}
          >
            {terminalTable(sample.processes)}
          </pre>
          <dl
            className={cn(
              typeClass("body"),
              "grid gap-x-8 gap-y-1 sm:grid-cols-[auto_1fr] sm:gap-y-2.5"
            )}
          >
            {commands.map(([command, meaning]) => (
              <div key={command} className="contents">
                <dt className="font-mono">{command}</dt>
                <dd className="text-muted-foreground max-sm:pb-2">{meaning}</dd>
              </div>
            ))}
          </dl>
        </section>

        <section className="flex flex-col gap-2">
          <h2 className={typeClass("display")} style={heading}>
            Your list stays on your Mac
          </h2>
          <p className={prose}>
            Porthog only reads. It cannot stop a process, it sends nothing
            anywhere, and the browser view answers your own computer only.
          </p>
        </section>
      </main>

      <footer className={cn(typeClass("caption"), "text-muted-foreground")}>
        For Macs with Apple silicon. This website counts visits with Kobbe.
      </footer>
    </div>
  )
}
